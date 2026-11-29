use crate::cell::CellState;
use std::fmt;
use std::ops::Index;
use std::ops::IndexMut;

#[derive(Clone, Debug)]
pub enum GridError {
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

    pub fn next_generation(&self, next: &mut Grid) {
        for j in 0..self.height {
            for i in 0..self.width {
                let mut count = 0;
                for (dx, dy) in [
                    (-1, -1),
                    (-1, 0),
                    (-1, 1),
                    (0, -1),
                    (0, 1),
                    (1, -1),
                    (1, 0),
                    (1, 1),
                ] {
                    let (Some(x), Some(y)) = (i.checked_add_signed(dx), j.checked_add_signed(dy))
                    else {
                        continue;
                    };

                    if let CellState::Alive = self[(x, y)] {
                        count += 1
                    }
                }
                let pos = (i, j);
                next[pos] = self[pos].next_state(count);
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
