use crate::cell::CellState;
use crate::grid::{Grid, GridError, validate_size};
use rand::RngExt;
use rand::SeedableRng;
use rand::rngs::StdRng;
use std::fmt;
use std::fs::File;
use std::io::Write;
use std::path::Path;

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
