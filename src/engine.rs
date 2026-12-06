use crate::cell::CellState;
use crate::grid::Grid;
use crate::grid::validate_size;
use color_eyre::Result;
use color_eyre::eyre::ensure;
use rand::RngExt;
use rand::SeedableRng;
use rand::rngs::StdRng;
use std::fmt;
use std::fs::File;
use std::io::Write;
use std::path::Path;

#[derive(Clone, Debug)]
pub enum EngineError {
    InvalidProbability(f64),
}

impl fmt::Display for EngineError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            EngineError::InvalidProbability(p) => write!(f, "Invalid Probability: {p}"),
        }
    }
}

impl std::error::Error for EngineError {}

pub struct Engine {
    grid: Grid,
    neighbours: Vec<u8>,
    generation: u64,
}

impl Engine {
    pub fn new(grid: Grid) -> Self {
        let neighbours = vec![0; grid.len()];
        Engine {
            grid,
            neighbours,
            generation: 0,
        }
    }

    pub fn grid(&self) -> &Grid {
        &self.grid
    }

    pub fn generation(&self) -> u64 {
        self.generation
    }

    pub fn step(&mut self) {
        self.count_neighbours();
        self.apply_rules();
        self.generation += 1;
    }

    pub fn count_neighbours(&mut self) {
        self.neighbours.fill(0);
        let (rows, cols) = (self.grid.rows(), self.grid.cols());

        for row in 0..rows {
            for (col, &cell) in self.grid[row].iter().enumerate() {
                if cell != CellState::Alive {
                    continue;
                }

                let row0 = row.saturating_sub(1);
                let col0 = col.saturating_sub(1);
                let row1 = (row + 1).min(rows - 1);
                let col1 = (col + 1).min(cols - 1);

                for r in row0..=row1 {
                    let start = r * cols;
                    for n in &mut self.neighbours[start + col0..=start + col1] {
                        *n += 1;
                    }
                }
                self.neighbours[row * cols + col] -= 1;
            }
        }
    }

    pub fn apply_rules(&mut self) {
        let flat_grid = self.grid.flat_mut();
        for (i, &count) in self.neighbours.iter().enumerate() {
            flat_grid[i] = flat_grid[i].next_state(count);
        }
    }
}

#[derive(Clone, Debug)]
#[allow(unused)]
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

pub fn random(rows: usize, cols: usize, probability: f64, seed: Option<u64>) -> Result<Grid> {
    validate_size(rows, cols, 1, 1)?;

    ensure!(
        probability.is_finite() && (0.0..=1.0).contains(&probability),
        EngineError::InvalidProbability(probability)
    );

    let mut rng = match seed {
        Some(seed) => StdRng::seed_from_u64(seed),
        None => StdRng::from_rng(&mut rand::rng()),
    };

    let mut grid = Grid::new(rows, cols)?;

    for cell in grid.flat_mut() {
        if rng.random_bool(probability) {
            *cell = CellState::Alive;
        }
    }

    Ok(grid)
}

pub fn block(rows: usize, cols: usize) -> Result<Grid> {
    validate_size(rows, cols, 2, 2)?;

    let mut grid = Grid::new(rows, cols)?;

    let (x0, y0) = (rows / 2, cols / 2);
    let (x1, y1) = (x0 - 1, y0 - 1);

    grid[x0][y0] = CellState::Alive;
    grid[x1][y0] = CellState::Alive;
    grid[x1][y1] = CellState::Alive;
    grid[x0][y1] = CellState::Alive;

    Ok(grid)
}

pub fn blinker(rows: usize, cols: usize) -> Result<Grid> {
    validate_size(rows, cols, 3, 1)?;

    let x = rows / 2;
    let y = cols / 2;
    let mut grid = Grid::new(rows, cols)?;

    grid[x][y - 1] = CellState::Alive;
    grid[x][y] = CellState::Alive;
    grid[x][y + 1] = CellState::Alive;

    Ok(grid)
}

pub fn glider(width: usize, height: usize) -> Result<Grid> {
    validate_size(width, height, 3, 3)?;

    let mid_x = width / 2;
    let mid_y = height / 2;
    let mut grid = Grid::new(width, height)?;

    grid[mid_x - 1][mid_y] = CellState::Alive;
    grid[mid_x][mid_y + 1] = CellState::Alive;
    grid[mid_x + 1][mid_y - 1] = CellState::Alive;
    grid[mid_x + 1][mid_y] = CellState::Alive;
    grid[mid_x + 1][mid_y + 1] = CellState::Alive;

    Ok(grid)
}

#[allow(unused)]
pub fn save(grid: &Grid, path: &Path) -> Result<()> {
    let mut file = File::create(path)?;

    let (rows, cols) = (grid.rows(), grid.cols());
    writeln!(file, "{} {}", rows, cols)?;

    for i in 0..rows {
        for (j, cell) in grid[i].iter().enumerate() {
            if let CellState::Alive = cell {
                writeln!(file, "{} {}", i, j)?;
            }
        }
    }

    Ok(())
}

#[allow(unused)]
pub fn load(path: &Path) -> Result<Grid> {
    let contents = std::fs::read_to_string(path)?;
    let lines: Vec<&str> = contents.lines().collect();

    let first_line = lines.first().ok_or(LoadError::InvalidDimensions)?;
    let mut dimensions = first_line.split_whitespace();

    let rows = dimensions.next().ok_or(LoadError::InvalidDimensions)?;
    let rows: usize = rows.parse()?;

    let cols = dimensions.next().ok_or(LoadError::InvalidDimensions)?;
    let cols: usize = cols.parse()?;

    if dimensions.next().is_some() {
        return Err(LoadError::InvalidDimensions.into());
    }

    let mut grid = Grid::new(rows, cols)?;

    for line in &lines[1..] {
        let mut pos = line.split_whitespace();
        let x = pos.next().ok_or(LoadError::InvalidCoordinates)?;
        let x: usize = x.parse()?;
        let y = pos.next().ok_or(LoadError::InvalidCoordinates)?;
        let y: usize = y.parse()?;

        if pos.next().is_some() {
            return Err(LoadError::InvalidCoordinates.into());
        }

        if x >= grid.rows() || y >= grid.cols() {
            return Err(LoadError::OutOfBounds.into());
        }
        grid[x][y] = CellState::Alive;
    }
    Ok(grid)
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn blinker_blinks() {
        let mut engine = Engine::new(blinker(5, 5).unwrap());

        let mut expected = Grid::new(5, 5).unwrap();
        expected[2][1] = CellState::Alive;
        expected[2][2] = CellState::Alive;
        expected[2][3] = CellState::Alive;
        assert_eq!(expected, engine.grid);

        engine.step();
        let mut expected = Grid::new(5, 5).unwrap();
        expected[1][2] = CellState::Alive;
        expected[2][2] = CellState::Alive;
        expected[3][2] = CellState::Alive;
        assert_eq!(expected, engine.grid);

        engine.step();
        let expected = blinker(5, 5).unwrap();
        assert_eq!(expected, engine.grid);
    }

    #[test]
    fn block_blocks() {
        let mut engine = Engine::new(block(6, 6).unwrap());
        let expected = engine.grid.clone();

        for _ in 0..100 {
            engine.step();
        }

        assert_eq!(expected, engine.grid);
    }

    #[test]
    fn rectangular_grid() {
        let mut actual = Grid::new(7, 5).unwrap();
        actual[2][2] = CellState::Alive;
        actual[3][2] = CellState::Alive;
        actual[4][2] = CellState::Alive;
        let mut engine = Engine::new(actual);

        engine.step();
        let mut expected = Grid::new(7, 5).unwrap();
        expected[3][1] = CellState::Alive;
        expected[3][2] = CellState::Alive;
        expected[3][3] = CellState::Alive;
        assert_eq!(expected, engine.grid);

        engine.step();
        let mut expected = Grid::new(7, 5).unwrap();
        expected[2][2] = CellState::Alive;
        expected[3][2] = CellState::Alive;
        expected[4][2] = CellState::Alive;
        assert_eq!(expected, engine.grid);
    }

    #[test]
    fn out_of_bounds_cells_are_dead() {
        let mut grid = Grid::new(5, 5).unwrap();
        grid[0][0] = CellState::Alive;
        let mut engine = Engine::new(grid);

        engine.step();
        let expected = Grid::new(5, 5).unwrap();
        assert_eq!(expected, engine.grid);
    }

    #[test]
    fn blinker_at_the_edge() {
        let mut expected = Grid::new(5, 5).unwrap();
        expected[1][0] = CellState::Alive;
        expected[1][1] = CellState::Alive;

        let mut actual = Grid::new(5, 5).unwrap();
        actual[0][0] = CellState::Alive;
        actual[1][0] = CellState::Alive;
        actual[2][0] = CellState::Alive;
        let mut engine = Engine::new(actual);
        engine.step();

        assert_eq!(expected, engine.grid);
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
    fn save_load() -> Result<()> {
        let file = TempFile::new("save_load");
        let mut expected = Grid::new(3, 3).unwrap();
        expected[0][0] = CellState::Alive;
        expected[1][1] = CellState::Alive;
        expected[2][2] = CellState::Alive;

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
