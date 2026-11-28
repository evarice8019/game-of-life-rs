use clap::{Args, Parser, Subcommand};

use std::{
    fmt,
    fmt::Write as _,
    io::{self, Write},
    path::PathBuf,
    thread,
    time::Duration,
};

#[derive(Args, Debug)]
struct GridArgs {
    /// Grid width
    #[arg(default_value_t = 25)]
    width: usize,
    /// Grid height
    #[arg(default_value_t = 25)]
    height: usize,
}

#[derive(Subcommand, Debug)]
enum Mode {
    /// Start with no Alive cells
    Empty(GridArgs),

    /// Start with random cell arrangement
    Random {
        #[command(flatten)]
        grid: GridArgs,

        #[arg(short, long, default_value_t = 0.5)]
        probability: f64,

        #[arg(long)]
        seed: Option<u64>,
    },

    /// Start with a Block
    Block(GridArgs),

    /// Start with a Blinker
    Blinker(GridArgs),

    /// Start with a Glider
    Glider(GridArgs),

    /// Load grid from a file
    Load { path: PathBuf },
}

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Cli {
    #[command(subcommand)]
    mode: Mode,

    /// Number of generations to simulate
    #[arg(short, long, default_value_t = 100, global = true)]
    generations: usize,

    /// Step duration in milliseconds
    #[arg(short, long, default_value_t = 100, global = true)]
    duration: u64,

    /// Saves the final grid to a file
    #[arg(long, global = true)]
    save: Option<PathBuf>,
}

#[derive(Clone, Debug)]
enum GridError {
    InvalidWidth(usize),
    InvalidHeight(usize),
    TooLarge,
    InvalidProbability(f64),
}

impl fmt::Display for GridError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            GridError::InvalidWidth(width) => write!(f, "Invalid width: {width}"),
            GridError::InvalidHeight(height) => write!(f, "Invalid height: {height}"),
            GridError::TooLarge => write!(f, "Grid dimensions too large"),
            GridError::InvalidProbability(p) => write!(f, "Invalid Probability: {p}"),
        }
    }
}

impl std::error::Error for GridError {}

#[derive(Clone, Debug)]
enum LoadError {
    InvalidDimensions,
    InvalidCoordinates,
    OutOfBounds,
}

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LoadError::InvalidDimensions => write!(f, "Input file invalid dimensions"),
            LoadError::InvalidCoordinates => write!(f, "Input file invalid coordinates"),
            LoadError::OutOfBounds => write!(f, "Input coordinates are out of bounds"),
        }
    }
}

impl std::error::Error for LoadError {}

mod grid {
    use crate::GridError;
    use std::fmt;
    use std::ops::{Index, IndexMut};

    const NEIGHBOURS: [(isize, isize); 8] = [
        (-1, -1),
        (-1, 0),
        (-1, 1),
        (0, -1),
        (0, 1),
        (1, -1),
        (1, 0),
        (1, 1),
    ];

    #[derive(Debug, Hash, Clone, Copy, Eq, PartialEq)]
    pub enum CellState {
        Alive,
        Dead,
    }

    pub fn validate_size(
        actual_width: usize,
        actual_height: usize,
        min_width: usize,
        min_height: usize,
    ) -> Result<(), GridError> {
        if actual_width < min_width {
            return Err(GridError::InvalidWidth(actual_width));
        }

        if actual_height < min_height {
            return Err(GridError::InvalidHeight(actual_height));
        }
        Ok(())
    }

    #[derive(Clone, PartialEq, Debug)]
    pub struct Grid {
        cells: Vec<CellState>,
        width: usize,
        height: usize,
    }

    impl Index<(usize, usize)> for Grid {
        type Output = CellState;

        fn index(&self, (x, y): (usize, usize)) -> &Self::Output {
            if x >= self.width || y >= self.height {
                &CellState::Dead
            } else {
                &self.cells[x + y * self.width]
            }
        }
    }

    impl IndexMut<(usize, usize)> for Grid {
        fn index_mut(&mut self, (x, y): (usize, usize)) -> &mut Self::Output {
            assert!(x < self.width && y < self.height);
            &mut self.cells[x + y * self.width]
        }
    }

    const MAX_CELLS: usize = 1_000_000;

    impl Grid {
        pub fn new(width: usize, height: usize) -> Result<Grid, GridError> {
            validate_size(width, height, 1, 1)?;

            let size = width
                .checked_mul(height)
                .filter(|&size| size <= MAX_CELLS)
                .ok_or(GridError::TooLarge)?;

            Ok(Grid {
                cells: vec![CellState::Dead; size],
                width,
                height,
            })
        }

        pub fn width(&self) -> usize {
            self.width
        }

        pub fn height(&self) -> usize {
            self.height
        }

        fn next_state(curr_state: CellState, neighbours: usize) -> CellState {
            match curr_state {
                CellState::Alive if (2..=3).contains(&neighbours) => CellState::Alive,
                CellState::Dead if neighbours == 3 => CellState::Alive,
                _ => CellState::Dead,
            }
        }

        pub fn next_generation(&self, next: &mut Grid) {
            for j in 0..self.height {
                for i in 0..self.width {
                    let mut count = 0;
                    for (dx, dy) in NEIGHBOURS {
                        let (Some(x), Some(y)) =
                            (i.checked_add_signed(dx), j.checked_add_signed(dy))
                        else {
                            continue;
                        };

                        if let CellState::Alive = self[(x, y)] {
                            count += 1
                        }
                    }
                    next[(i, j)] = Grid::next_state(self[(i, j)], count);
                }
            }
        }
    }

    impl fmt::Display for Grid {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            for row in self.cells.chunks(self.width) {
                for cell in row {
                    match cell {
                        CellState::Alive => write!(f, "#")?,
                        CellState::Dead => write!(f, ".")?,
                    }
                }
                writeln!(f)?;
            }
            Ok(())
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn empty_grid() {
            let grid = Grid::new(101, 101).unwrap();

            assert!(grid.cells.iter().all(|&c| c == CellState::Dead));
        }
    }
}

mod sim {
    use crate::grid::{CellState, Grid, validate_size};
    use crate::{GridError, LoadError};
    use rand::{RngExt, SeedableRng, rngs::StdRng};
    use std::fs::File;
    use std::io::Write;
    use std::path::Path;

    pub fn step(grid: &mut Grid, next_grid: &mut Grid) {
        grid.next_generation(next_grid);
        std::mem::swap(grid, next_grid);
    }

    pub fn random(
        width: usize,
        height: usize,
        probability: f64,
        seed: Option<u64>,
    ) -> Result<Grid, GridError> {
        validate_size(width, height, 1, 1)?;

        if !probability.is_finite() || !(0.0..=1.0).contains(&probability) {
            return Err(GridError::InvalidProbability(probability));
        }

        let mut rng = match seed {
            Some(seed) => StdRng::seed_from_u64(seed),
            None => StdRng::from_rng(&mut rand::rng()),
        };

        let mut grid = Grid::new(width, height)?;

        for j in 0..height {
            for i in 0..width {
                if rng.random_bool(probability) {
                    grid[(i, j)] = CellState::Alive;
                }
            }
        }

        Ok(grid)
    }

    pub fn block(width: usize, height: usize) -> Result<Grid, GridError> {
        validate_size(width, height, 2, 2)?;

        let mut grid = Grid::new(width, height)?;

        let (x0, y0) = (width / 2, height / 2);
        let (x1, y1) = (x0 - 1, y0 - 1);

        grid[(x0, y0)] = CellState::Alive;
        grid[(x1, y0)] = CellState::Alive;
        grid[(x1, y1)] = CellState::Alive;
        grid[(x0, y1)] = CellState::Alive;

        Ok(grid)
    }

    pub fn blinker(width: usize, height: usize) -> Result<Grid, GridError> {
        validate_size(width, height, 3, 1)?;

        let mid_x = width / 2;
        let mid_y = height / 2;
        let mut grid = Grid::new(width, height)?;

        grid[(mid_x - 1, mid_y)] = CellState::Alive;
        grid[(mid_x, mid_y)] = CellState::Alive;
        grid[(mid_x + 1, mid_y)] = CellState::Alive;

        Ok(grid)
    }

    pub fn glider(width: usize, height: usize) -> Result<Grid, GridError> {
        validate_size(width, height, 3, 3)?;

        let mid_x = width / 2;
        let mid_y = height / 2;
        let mut grid = Grid::new(width, height)?;

        grid[(mid_x - 1, mid_y)] = CellState::Alive;
        grid[(mid_x, mid_y + 1)] = CellState::Alive;
        grid[(mid_x + 1, mid_y - 1)] = CellState::Alive;
        grid[(mid_x + 1, mid_y)] = CellState::Alive;
        grid[(mid_x + 1, mid_y + 1)] = CellState::Alive;

        Ok(grid)
    }

    pub fn save(grid: &Grid, path: &Path) -> Result<(), Box<dyn std::error::Error>> {
        let mut file = File::create(path)?;

        let (w, h) = (grid.width(), grid.height());
        writeln!(file, "{} {}", w, h)?;

        for j in 0..h {
            for i in 0..w {
                if let CellState::Alive = grid[(i, j)] {
                    writeln!(file, "{} {}", i, j)?;
                }
            }
        }

        Ok(())
    }

    pub fn load(path: &Path) -> Result<Grid, Box<dyn std::error::Error>> {
        let contents = std::fs::read_to_string(path)?;
        let lines: Vec<&str> = contents.lines().collect();

        let first_line = lines.first().ok_or(LoadError::InvalidDimensions)?;
        let mut dimensions = first_line.split_whitespace();

        let width = dimensions.next().ok_or(LoadError::InvalidDimensions)?;
        let width: usize = width.parse()?;

        let height = dimensions.next().ok_or(LoadError::InvalidDimensions)?;
        let height: usize = height.parse()?;

        if dimensions.next().is_some() {
            return Err(LoadError::InvalidDimensions.into());
        }

        let mut grid = Grid::new(width, height)?;

        for line in &lines[1..] {
            let mut pos = line.split_whitespace();
            let x = pos.next().ok_or(LoadError::InvalidCoordinates)?;
            let x: usize = x.parse()?;
            let y = pos.next().ok_or(LoadError::InvalidCoordinates)?;
            let y: usize = y.parse()?;

            if pos.next().is_some() {
                return Err(LoadError::InvalidCoordinates.into());
            }

            if x >= grid.width() || y >= grid.height() {
                return Err(LoadError::OutOfBounds.into());
            }
            grid[(x, y)] = CellState::Alive;
        }
        Ok(grid)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn blinker_blinks() {
            let mut actual = blinker(5, 5).unwrap();
            let mut next_grid = actual.clone();

            let mut expected = Grid::new(5, 5).unwrap();
            expected[(1, 2)] = CellState::Alive;
            expected[(2, 2)] = CellState::Alive;
            expected[(3, 2)] = CellState::Alive;
            assert_eq!(expected, actual);

            step(&mut actual, &mut next_grid);
            let mut expected = Grid::new(5, 5).unwrap();
            expected[(2, 1)] = CellState::Alive;
            expected[(2, 2)] = CellState::Alive;
            expected[(2, 3)] = CellState::Alive;
            assert_eq!(expected, actual);

            step(&mut actual, &mut next_grid);
            let expected = blinker(5, 5).unwrap();
            assert_eq!(expected, actual);
        }

        #[test]
        fn block_blocks() {
            let mut actual = block(6, 6).unwrap();
            let mut next_grid = actual.clone();
            let expected = actual.clone();

            for _ in 0..100 {
                step(&mut actual, &mut next_grid);
            }

            assert_eq!(expected, actual);
        }

        #[test]
        fn rectangular_grid() {
            let mut actual = Grid::new(7, 5).unwrap();
            let mut next_grid = actual.clone();
            actual[(2, 2)] = CellState::Alive;
            actual[(3, 2)] = CellState::Alive;
            actual[(4, 2)] = CellState::Alive;

            step(&mut actual, &mut next_grid);

            let mut expected = Grid::new(7, 5).unwrap();
            expected[(3, 1)] = CellState::Alive;
            expected[(3, 2)] = CellState::Alive;
            expected[(3, 3)] = CellState::Alive;
            assert_eq!(expected, actual);

            step(&mut actual, &mut next_grid);

            let mut expected = Grid::new(7, 5).unwrap();
            expected[(2, 2)] = CellState::Alive;
            expected[(3, 2)] = CellState::Alive;
            expected[(4, 2)] = CellState::Alive;
            assert_eq!(expected, actual);
        }

        #[test]
        fn out_of_bounds_cells_are_dead() {
            let mut grid = Grid::new(5, 5).unwrap();
            grid[(0, 0)] = CellState::Alive;

            assert_eq!(grid[(0, 0)], CellState::Alive);

            assert_eq!(grid[(5, 0)], CellState::Dead);
            assert_eq!(grid[(0, 5)], CellState::Dead);
            assert_eq!(grid[(5, 5)], CellState::Dead);
        }

        #[test]
        fn blinker_at_the_edge() {
            let mut expected = Grid::new(5, 5).unwrap();
            expected[(1, 0)] = CellState::Alive;
            expected[(1, 1)] = CellState::Alive;

            let mut actual = Grid::new(5, 5).unwrap();
            let mut next_grid = actual.clone();
            actual[(0, 0)] = CellState::Alive;
            actual[(1, 0)] = CellState::Alive;
            actual[(2, 0)] = CellState::Alive;
            step(&mut actual, &mut next_grid);

            assert_eq!(expected, actual);
        }

        struct TempFile {
            path: std::path::PathBuf,
        }
        impl TempFile {
            fn new(file_name: &str) -> Self {
                let unique_name = format!("{}_{}", std::process::id(), file_name);
                Self {
                    path: std::env::temp_dir().join(unique_name),
                }
            }
        }

        impl Drop for TempFile {
            fn drop(&mut self) {
                let _ = std::fs::remove_file(&self.path);
            }
        }

        #[test]
        fn save_load() -> Result<(), Box<dyn std::error::Error>> {
            let file = TempFile::new("save_load");
            let mut expected = Grid::new(255, 255).unwrap();
            expected[(0, 0)] = CellState::Alive;
            expected[(122, 122)] = CellState::Alive;
            expected[(223, 223)] = CellState::Alive;

            save(&expected, &file.path)?;
            let actual = load(&file.path)?;

            assert_eq!(expected, actual);
            Ok(())
        }

        #[test]
        fn load_empty_file() {
            let file = TempFile::new("load_empty_file");
            std::fs::write(&file.path, "").unwrap();

            let result = load(&file.path);

            assert!(result.is_err());
        }

        #[test]
        fn load_out_of_bounds() {
            let file = TempFile::new("load_out_of_bounds");
            std::fs::write(&file.path, "5 5\n10 10\n").unwrap();

            let result = load(&file.path);

            assert!(result.is_err());
        }

        #[test]
        fn load_invalid_coordinates() {
            let file = TempFile::new("load_invalid_coordinates");
            std::fs::write(&file.path, "5 5\n1 2 3\n").unwrap();

            let result = load(&file.path);

            assert!(result.is_err());
        }

        #[test]
        fn load_too_big() {
            let file = TempFile::new("load_too_big");
            std::fs::write(&file.path, "99999 99999\n").unwrap();

            let result = load(&file.path);

            assert!(result.is_err());
        }
    }
}
struct Renderer<W: Write> {
    frame: String,
    out: W,
}

impl<W: Write> Renderer<W> {
    fn new(mut out: W) -> io::Result<Self> {
        // clear screen
        write!(out, "\x1B[2J")?;
        out.flush()?;
        Ok(Self {
            frame: String::new(),
            out,
        })
    }

    fn render(&mut self, generation: usize, grid: &Grid) -> io::Result<()> {
        self.frame.clear();
        self.frame.push_str("\x1B[H");
        writeln!(self.frame, "Generation {generation}").unwrap();
        write!(self.frame, "{grid}").unwrap();

        self.out.write_all(self.frame.as_bytes())?;
        self.out.flush()
    }
}

use grid::Grid;
use sim::{blinker, block, glider, random};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Cli::parse();

    let mut grid = match args.mode {
        Mode::Empty(grid) => Grid::new(grid.width, grid.height)?,
        Mode::Random {
            grid,
            probability,
            seed,
        } => random(grid.width, grid.height, probability, seed)?,
        Mode::Block(grid) => block(grid.width, grid.height)?,
        Mode::Blinker(grid) => blinker(grid.width, grid.height)?,
        Mode::Glider(grid) => glider(grid.width, grid.height)?,
        Mode::Load { path } => sim::load(&path)?,
    };

    let mut next_grid = grid.clone();
    let mut renderer = Renderer::new(io::stdout().lock())?;

    renderer.render(0, &grid)?;

    for i in 1..=args.generations {
        sim::step(&mut grid, &mut next_grid);
        renderer.render(i, &grid)?;
        thread::sleep(Duration::from_millis(args.duration));
    }

    if let Some(path) = args.save {
        sim::save(&grid, &path)?;
    }

    Ok(())
}
