use clap::{Args, Parser, Subcommand, ValueEnum};

use std::fmt;

use std::{
    fmt::Write as _,
    io::{self, Write},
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

#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
enum BlockPosition {
    Center,
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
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
    },

    /// Start with a Block
    Block {
        #[command(flatten)]
        grid: GridArgs,

        #[arg(short, long, value_enum, default_value_t = BlockPosition::Center)]
        position: BlockPosition,
    },

    /// Start with a Blinker
    Blinker(GridArgs),

    /// Start with a Glider
    Glider(GridArgs),
}

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Cli {
    #[command(subcommand)]
    mode: Mode,

    /// Number of generations to simulate
    #[arg(short, long, default_value_t = 100)]
    generations: usize,

    /// Step duration
    #[arg(short, long, default_value_t = 100)]
    duration: u64,
}

#[derive(Clone, Debug)]
enum GridError {
    InvalidWidth(usize),
    InvalidHeight(usize),
    SizeOverflow,
    InvalidProbability(f64),
}

impl fmt::Display for GridError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            GridError::InvalidWidth(width) => write!(f, "Invalid width: {width}"),
            GridError::InvalidHeight(height) => write!(f, "Invalid height: {height}"),
            GridError::SizeOverflow => write!(f, "Grid dimensions too large"),
            GridError::InvalidProbability(p) => write!(f, "Invalid Probability: {p}"),
        }
    }
}

impl std::error::Error for GridError {}

// #[derive(Clone, PartialEq, Debug)]
// struct SparseGrid {
//     cells: HashSet<(usize, usize)>,
//     width: usize,
//     height: usize,
// }

// impl SparseGrid {
//     pub fn new(width: usize, height: usize) -> Result<SparseGrid, GridError> {
//         Ok(SparseGrid {
//             cells: HashSet::new(),
//             width,
//             height,
//         })
//     }
// }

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
            &mut self.cells[x + y * self.width]
        }
    }

    impl Grid {
        pub fn new(width: usize, height: usize) -> Result<Grid, GridError> {
            validate_size(width, height, 1, 1)?;

            let size = width.checked_mul(height).ok_or(GridError::SizeOverflow)?;
            Ok(Grid {
                cells: vec![CellState::Dead; size],
                width,
                height,
            })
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

                        match self[(x, y)] {
                            CellState::Alive => count += 1,
                            _ => {}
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
    use crate::BlockPosition;
    use crate::GridError;
    use crate::grid::{CellState, Grid, validate_size};
    use rand::RngExt;

    pub fn step(grid: &mut Grid, next_grid: &mut Grid) {
        grid.next_generation(next_grid);
        std::mem::swap(grid, next_grid);
    }

    pub fn random(width: usize, height: usize, probability: f64) -> Result<Grid, GridError> {
        validate_size(width, height, 1, 1)?;

        if !probability.is_finite() || !(0.0..=1.0).contains(&probability) {
            return Err(GridError::InvalidProbability(probability));
        }

        let mut rng = rand::rng();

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

    pub fn block(width: usize, height: usize, position: BlockPosition) -> Result<Grid, GridError> {
        validate_size(width, height, 2, 2)?;

        let mut grid = Grid::new(width, height)?;

        let (x0, y0) = match position {
            BlockPosition::Center => (width / 2, height / 2),
            BlockPosition::TopLeft => (1, 1),
            BlockPosition::TopRight => (width - 1, 1),
            BlockPosition::BottomLeft => (1, height - 1),
            BlockPosition::BottomRight => (width - 1, height - 1),
        };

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

    #[cfg(test)]
    mod tests {
        use super::*;

        // #[test]
        // fn empty_grid() {
        //     let grid = Grid::new(101, 101).unwrap();

        //     assert!(grid.cells.iter().all(|&c| c == CellState::Dead));
        // }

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
            let mut actual = block(6, 6, BlockPosition::Center).unwrap();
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
        Mode::Empty(grid) => grid::Grid::new(grid.width, grid.height)?,
        Mode::Random { grid, probability } => random(grid.width, grid.height, probability)?,
        Mode::Block { grid, position } => block(grid.width, grid.height, position)?,
        Mode::Blinker(grid) => blinker(grid.width, grid.height)?,
        Mode::Glider(grid) => glider(grid.width, grid.height)?,
    };

    let mut next_grid = grid.clone();
    let mut renderer = Renderer::new(io::stdout().lock())?;

    renderer.render(0, &grid)?;

    for i in 1..=args.generations {
        renderer.render(i, &grid)?;
        sim::step(&mut grid, &mut next_grid);
        thread::sleep(Duration::from_millis(args.duration));
    }
    Ok(())
}
