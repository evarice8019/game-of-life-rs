use super::CellState;
use super::Grid;
use serde::Deserialize;
use serde::Serialize;

#[derive(Serialize, Deserialize)]
pub struct GridData {
    rows: usize,
    cols: usize,
    indices: Vec<usize>,
}

impl From<Grid> for GridData {
    fn from(grid: Grid) -> Self {
        let indices: Vec<usize> = grid
            .cells
            .iter()
            .enumerate()
            .filter_map(|(index, &value)| (value == CellState::Alive).then_some(index))
            .collect();

        GridData {
            rows: grid.rows,
            cols: grid.cols,
            indices,
        }
    }
}

impl TryFrom<GridData> for Grid {
    type Error = String;

    fn try_from(data: GridData) -> Result<Self, Self::Error> {
        let mut grid = Grid::new(data.rows, data.cols)
            .map_err(|e| format!("Invalid grid dimensions: {e:?}"))?;

        let flat = grid.flat_mut();

        for i in data.indices {
            let cell = flat
                .get_mut(i)
                .ok_or_else(|| format!("Cell index {i} out of bounds"))?;
            *cell = CellState::Alive;
        }

        Ok(grid)
    }
}

// impl<'de> Deserialize<'de> for Grid {
//     fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
//     where
//         D: Deserializer<'de>,
//     {
//         let data = GridData::deserialize(deserializer)?;
//         Grid::try_from(data).map_err(serde::de::Error::custom)
//     }
// }

// impl Serialize for Grid {
//     fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
//     where
//         S: serde::Serializer,
//     {
//         GridData::from(self).serialize(serializer)
//     }
// }

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn empty_grid() {
        let grid = Grid::new(3, 3).unwrap();

        let actual = serde_json::to_value(&grid).unwrap();
        let expected = json!({"rows": 3, "cols": 3, "indices": []});

        assert_eq!(expected, actual);
    }

    #[test]
    fn diagonal_grid() {
        let mut grid = Grid::new(3, 3).unwrap();
        grid[0][0] = CellState::Alive; // 0
        grid[1][1] = CellState::Alive; // 4
        grid[2][2] = CellState::Alive; // 8

        let actual = serde_json::to_value(&grid).unwrap();
        let expected = json!({"rows": 3, "cols": 3, "indices": [0,4,8]});

        assert_eq!(expected, actual);
    }

    #[test]
    fn serialize_and_deserialize_empty() {
        let expected = Grid::new(3, 3).unwrap();
        let data = serde_json::to_string(&expected).unwrap();
        let actual: Grid = serde_json::from_str(&data).unwrap();

        assert_eq!(expected, actual);
    }

    #[test]
    fn serialize_and_deserialize_diagonal() {
        let mut expected = Grid::new(3, 3).unwrap();
        expected[0][0] = CellState::Alive; // 0
        expected[1][1] = CellState::Alive; // 4
        expected[2][2] = CellState::Alive; // 8
        let data = serde_json::to_string(&expected).unwrap();
        let actual: Grid = serde_json::from_str(&data).unwrap();

        assert_eq!(expected, actual);
    }

    #[test]
    fn deserialize_too_big() {
        let result: Result<Grid, serde_json::Error> =
            serde_json::from_value(json!({"rows": 99999, "cols": 99999, "indices": []}));
        assert!(result.is_err());
    }

    #[test]
    fn deserialize_out_of_bounds_index() {
        let result: Result<Grid, serde_json::Error> =
            serde_json::from_value(json!({"rows": 3, "cols": 3, "indices": [99999]}));
        assert!(result.is_err());
    }
}
