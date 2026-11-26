use clap::{Parser, ValueEnum};

use rand::RngExt;
use std::fmt;
use std::{
    fmt::Write as _,
    io::{self, Write},
    thread,
    time::Duration,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
enum Mode {
    Empty,
    Random,
    Block,
    Blinker,
    Glider,
}

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    width: usize,
    height: usize,

    #[arg(value_enum, default_value_t = Mode::Empty)]
    mode: Mode,

    #[arg(short, long, default_value_t = 0.5)]
    probability: f64,

    #[arg(short, long, default_value_t = 100)]
    generations: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CellState {
    Alive,
    Dead,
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

#[derive(Clone, PartialEq, Debug)]
struct Grid {
    cells: Vec<CellState>,
    width: usize,
    height: usize,
}

impl Grid {
    fn new(width: usize, height: usize) -> Result<Grid, GridError> {
        Grid::validate_size(width, height, 1, 1)?;

        let size = width.checked_mul(height).ok_or(GridError::SizeOverflow)?;
        Ok(Grid {
            cells: vec![CellState::Dead; size],
            width,
            height,
        })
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

    fn random(width: usize, height: usize, probability: f64) -> Result<Grid, GridError> {
        Grid::validate_size(width, height, 1, 1)?;
        if probability < 0.0 || probability > 1.0 {
            return Err(GridError::InvalidProbability(probability));
        }
        let size = width.checked_mul(height).ok_or(GridError::SizeOverflow)?;
        let mut rng = rand::rng();

        Ok(Grid {
            cells: {
                (0..size)
                    .map(|_| {
                        if rng.random_bool(probability) {
                            CellState::Alive
                        } else {
                            CellState::Dead
                        }
                    })
                    .collect()
            },
            width,
            height,
        })
    }

    fn block(width: usize, height: usize) -> Result<Grid, GridError> {
        Grid::validate_size(width, height, 2, 2)?;

        let mut grid = Grid::new(width, height)?;

        let x1 = width / 2;
        let y1 = height / 2;
        let x0 = x1 - 1;
        let y0 = y1 - 1;

        grid.set_cell(CellState::Alive, x0, y0);
        grid.set_cell(CellState::Alive, x1, y0);
        grid.set_cell(CellState::Alive, x1, y1);
        grid.set_cell(CellState::Alive, x0, y1);

        Ok(grid)
    }

    fn blinker(width: usize, height: usize) -> Result<Grid, GridError> {
        Grid::validate_size(width, height, 3, 1)?;

        let mid_x = width / 2;
        let mid_y = height / 2;
        let mut grid = Grid::new(width, height)?;

        grid.set_cell(CellState::Alive, mid_x - 1, mid_y);
        grid.set_cell(CellState::Alive, mid_x, mid_y);
        grid.set_cell(CellState::Alive, mid_x + 1, mid_y);

        Ok(grid)
    }

    fn glider(width: usize, height: usize) -> Result<Grid, GridError> {
        Grid::validate_size(width, height, 3, 3)?;

        let mid_x = width / 2;
        let mid_y = height / 2;
        let mut grid = Grid::new(width, height)?;

        grid.set_cell(CellState::Alive, mid_x - 1, mid_y);
        grid.set_cell(CellState::Alive, mid_x, mid_y + 1);
        grid.set_cell(CellState::Alive, mid_x + 1, mid_y - 1);
        grid.set_cell(CellState::Alive, mid_x + 1, mid_y);
        grid.set_cell(CellState::Alive, mid_x + 1, mid_y + 1);

        Ok(grid)
    }

    fn set_cell(&mut self, state: CellState, i: usize, j: usize) {
        self.cells[i + j * self.width] = state;
    }

    fn get_cell(&self, i: usize, j: usize) -> CellState {
        // if i or j are out of bounds, then treat it as a dead tile
        if i >= self.width || j >= self.height {
            return CellState::Dead;
        }

        self.cells[i + j * self.width]
    }

    fn next_state(curr_state: CellState, neighbours: usize) -> CellState {
        match curr_state {
            CellState::Alive => {
                if neighbours < 2 || neighbours > 3 {
                    CellState::Dead
                } else {
                    CellState::Alive
                }
            }
            CellState::Dead => {
                if neighbours == 3 {
                    CellState::Alive
                } else {
                    CellState::Dead
                }
            }
        }
    }

    fn step(&mut self) {
        let mut next_cells = self.cells.clone();

        for i in 0..self.width {
            for j in 0..self.height {
                let mut count = 0;
                for (dx, dy) in NEIGHBOURS {
                    let (Some(x), Some(y)) = (i.checked_add_signed(dx), j.checked_add_signed(dy))
                    else {
                        continue;
                    };

                    match self.get_cell(x, y) {
                        CellState::Alive => count += 1,
                        _ => {}
                    }
                }
                let index = i + j * self.width;
                next_cells[index] = Grid::next_state(self.get_cell(i, j), count);
            }
        }

        self.cells = next_cells;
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

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("Hello, world!");

    let args = Args::parse();

    let mut grid = match args.mode {
        Mode::Empty => Grid::new(args.width, args.height)?,
        Mode::Random => Grid::random(args.width, args.height, args.probability)?,
        Mode::Block => Grid::block(args.width, args.height)?,
        Mode::Blinker => Grid::blinker(args.width, args.height)?,
        Mode::Glider => Grid::glider(args.width, args.height)?,
    };

    let mut frame = String::new();

    let mut out = io::stdout().lock();

    // clear screen
    write!(out, "\x1B[2J")?;

    for i in 0..args.generations {
        frame.clear();
        frame.push_str("\x1B[H");
        writeln!(frame, "Generation {i}")?;
        write!(frame, "{grid}")?;

        out.write_all(frame.as_bytes())?;
        out.flush()?;

        grid.step();
        thread::sleep(Duration::from_millis(100));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_grid() {
        let grid = Grid::new(101, 101).unwrap();

        assert!(grid.cells.iter().all(|&c| c == CellState::Dead));
    }

    #[test]
    fn blinker_blinks() {
        let mut actual = Grid::blinker(5, 5).unwrap();

        let mut expected = Grid::new(5, 5).unwrap();
        expected.set_cell(CellState::Alive, 1, 2);
        expected.set_cell(CellState::Alive, 2, 2);
        expected.set_cell(CellState::Alive, 3, 2);
        assert_eq!(expected, actual);

        actual.step();
        let mut expected = Grid::new(5, 5).unwrap();
        expected.set_cell(CellState::Alive, 2, 1);
        expected.set_cell(CellState::Alive, 2, 2);
        expected.set_cell(CellState::Alive, 2, 3);
        assert_eq!(expected, actual);

        actual.step();
        let expected = Grid::blinker(5, 5).unwrap();
        assert_eq!(expected, actual);
    }

    #[test]
    fn block_blocks() {
        let mut actual = Grid::block(6, 6).unwrap();

        let expected = actual.clone();

        for _ in 0..100 {
            actual.step()
        }

        assert_eq!(expected, actual);
    }

    #[test]
    fn rectangular_grid() {
        let mut actual = Grid::new(7, 5).unwrap();
        actual.set_cell(CellState::Alive, 2, 2);
        actual.set_cell(CellState::Alive, 3, 2);
        actual.set_cell(CellState::Alive, 4, 2);

        actual.step();

        let mut expected = Grid::new(7, 5).unwrap();
        expected.set_cell(CellState::Alive, 3, 1);
        expected.set_cell(CellState::Alive, 3, 2);
        expected.set_cell(CellState::Alive, 3, 3);
        assert_eq!(expected, actual);

        actual.step();

        let mut expected = Grid::new(7, 5).unwrap();
        expected.set_cell(CellState::Alive, 2, 2);
        expected.set_cell(CellState::Alive, 3, 2);
        expected.set_cell(CellState::Alive, 4, 2);
        assert_eq!(expected, actual);
    }

    #[test]
    fn out_of_bounds_cells_are_dead() {
        let mut grid = Grid::new(5, 5).unwrap();
        grid.set_cell(CellState::Alive, 0, 0);

        assert_eq!(grid.get_cell(0, 0), CellState::Alive);

        assert_eq!(grid.get_cell(5, 0), CellState::Dead);
        assert_eq!(grid.get_cell(0, 5), CellState::Dead);
        assert_eq!(grid.get_cell(5, 5), CellState::Dead);
    }

    #[test]
    fn blinker_at_the_edge() {
        let mut expected = Grid::new(5, 5).unwrap();
        expected.set_cell(CellState::Alive, 1, 0);
        expected.set_cell(CellState::Alive, 1, 1);

        let mut actual = Grid::new(5, 5).unwrap();
        actual.set_cell(CellState::Alive, 0, 0);
        actual.set_cell(CellState::Alive, 1, 0);
        actual.set_cell(CellState::Alive, 2, 0);
        actual.step();

        assert_eq!(expected, actual);
    }
}
