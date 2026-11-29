#[derive(Debug, Hash, Clone, Copy, Eq, PartialEq)]
pub enum CellState {
    Alive,
    Dead,
}

impl CellState {
    pub fn next_state(self, neighbours: usize) -> CellState {
        match self {
            CellState::Alive if (2..=3).contains(&neighbours) => CellState::Alive,
            CellState::Dead if neighbours == 3 => CellState::Alive,
            _ => CellState::Dead,
        }
    }
}
