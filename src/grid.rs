mod serialization;

use crate::cell::CellState;
use color_eyre::Result;
use color_eyre::eyre::ensure;
use serde::Deserialize;
use serde::Serialize;
use serialization::GridData;
use std::fmt;
use std::ops::Index;
use std::ops::IndexMut;

const MAX_CELLS: usize = 1_000_000;

#[derive(Clone, Debug)]
pub enum GridError {
    InvalidRows(usize),
    InvalidCols(usize),
    TooLarge,
}

impl fmt::Display for GridError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            GridError::InvalidRows(rows) => write!(f, "Invalid row count: {rows}"),
            GridError::InvalidCols(cols) => write!(f, "Invalid column count: {cols}"),
            GridError::TooLarge => write!(f, "Grid dimensions too large"),
        }
    }
}

impl std::error::Error for GridError {}

pub fn validate_size(
    actual_rows: usize,
    actual_cols: usize,
    min_rows: usize,
    min_cols: usize,
) -> Result<()> {
    ensure!(actual_rows >= min_rows, GridError::InvalidRows(actual_rows));
    ensure!(actual_cols >= min_cols, GridError::InvalidCols(actual_cols));
    Ok(())
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(try_from = "GridData", into = "GridData")]
pub struct Grid {
    cells: Vec<CellState>,
    rows: usize,
    cols: usize,
}

impl Grid {
    pub fn new(rows: usize, cols: usize) -> Result<Grid> {
        validate_size(rows, cols, 1, 1)?;

        let size = rows
            .checked_mul(cols)
            .filter(|&size| size <= MAX_CELLS)
            .ok_or(GridError::TooLarge)?;

        Ok(Grid {
            cells: vec![CellState::Dead; size],
            rows,
            cols,
        })
    }

    pub fn rows(&self) -> usize {
        self.rows
    }

    pub fn cols(&self) -> usize {
        self.cols
    }

    pub fn len(&self) -> usize {
        self.cells.len()
    }

    pub fn flat_mut(&mut self) -> &mut [CellState] {
        &mut self.cells
    }

    pub fn live_cells(&self) -> impl Iterator<Item = (i32, i32)> + '_ {
        self.cells
            .chunks_exact(self.cols)
            .enumerate()
            .flat_map(|(y, rows)| {
                rows.iter().enumerate().filter_map(move |(x, cells)| {
                    (*cells == CellState::Alive).then_some((x as i32, y as i32))
                })
            })
    }
}

impl Index<usize> for Grid {
    type Output = [CellState];

    fn index(&self, row: usize) -> &Self::Output {
        assert!(row < self.rows);
        &self.cells[row * self.cols..][..self.cols]
    }
}

impl IndexMut<usize> for Grid {
    fn index_mut(&mut self, row: usize) -> &mut Self::Output {
        assert!(row < self.rows);
        &mut self.cells[row * self.cols..][..self.cols]
    }
}

impl fmt::Display for Grid {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for row in self.cells.chunks(self.cols) {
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
        assert_eq!(grid.len(), 10201);
    }

    #[test]
    #[should_panic]
    fn row_out_of_bounds() {
        let grid = Grid::new(2, 3).unwrap();
        let _ = grid[2];
    }

    #[test]
    #[should_panic]
    fn column_out_of_bounds() {
        let grid = Grid::new(2, 3).unwrap();
        let _ = grid[0][3];
    }

    #[test]
    fn wide_grid() {
        let empty_grid = Grid::new(5, 10).unwrap();

        let mut grid = empty_grid.clone();
        grid[0][0] = CellState::Alive;
        assert_eq!(CellState::Alive, grid.cells[0]);
        assert_ne!(empty_grid, grid);

        let mut grid = empty_grid.clone();
        grid[4][9] = CellState::Alive;
        assert_eq!(CellState::Alive, grid.cells[49]);
        assert_ne!(empty_grid, grid);

        let mut grid = empty_grid.clone();
        grid[0][9] = CellState::Alive;
        assert_eq!(CellState::Alive, grid.cells[9]);
        assert_ne!(empty_grid, grid);

        let mut grid = empty_grid.clone();
        grid[4][0] = CellState::Alive;
        assert_eq!(CellState::Alive, grid.cells[40]);
        assert_ne!(empty_grid, grid);

        let mut grid = empty_grid.clone();
        grid[2][5] = CellState::Alive;
        assert_eq!(CellState::Alive, grid.cells[25]);
        assert_ne!(empty_grid, grid);
    }

    #[test]
    fn tall_grid() {
        let empty_grid = Grid::new(10, 5).unwrap();

        let mut grid = empty_grid.clone();
        grid[0][0] = CellState::Alive;
        assert_eq!(CellState::Alive, grid.cells[0]);
        assert_ne!(empty_grid, grid);

        let mut grid = empty_grid.clone();
        grid[9][4] = CellState::Alive;
        assert_eq!(CellState::Alive, grid.cells[49]);
        assert_ne!(empty_grid, grid);

        let mut grid = empty_grid.clone();
        grid[9][0] = CellState::Alive;
        assert_eq!(CellState::Alive, grid.cells[45]);
        assert_ne!(empty_grid, grid);

        let mut grid = empty_grid.clone();
        grid[0][4] = CellState::Alive;
        assert_eq!(CellState::Alive, grid.cells[4]);
        assert_ne!(empty_grid, grid);

        let mut grid = empty_grid.clone();
        grid[5][2] = CellState::Alive;
        assert_eq!(CellState::Alive, grid.cells[27]);
        assert_ne!(empty_grid, grid);
    }

    #[test]
    fn dimensions_and_display() {
        let grid = Grid::new(2, 3).unwrap();

        assert_eq!(2, grid.rows());
        assert_eq!(3, grid.cols());
        assert_eq!("...\n...\n", grid.to_string());
    }
}
