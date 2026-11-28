// use clap::{Args, Parser, Subcommand, ValueEnum};

// use crate::grid::Grid;

// use std::fmt;
// use std::{
//     fmt::Write as _,
//     io::{self, Write},
//     thread,
//     time::Duration,
// };

// #[derive(Args, Debug)]
// struct GridArgs {
//     /// Grid width
//     #[arg(default_value_t = 25)]
//     width: usize,
//     /// Grid height
//     #[arg(default_value_t = 25)]
//     height: usize,
// }

// #[derive(Subcommand, Debug)]

// enum Mode {
//     /// Start with no Alive cells
//     Empty(GridArgs),

//     /// Start with random cell arrangement
//     Random {
//         #[command(flatten)]
//         grid: GridArgs,

//         /// percentage of Alive cells
//         #[arg(short, long, default_value_t = 0.5)]
//         probability: f64,
//     },

//     /// Start with a Block
//     Block(GridArgs),

//     /// Start with a Blinker
//     Blinker(GridArgs),

//     /// Start with a Glider
//     Glider(GridArgs),
// }

// #[derive(Parser, Debug)]
// #[command(version, about, long_about = None)]
// struct Cli {
//     #[command(subcommand)]
//     subcommand: Mode,

//     /// Number of generations to simulate
//     #[arg(short, long, default_value_t = 100)]
//     generations: usize,

//     /// Step duration
//     #[arg(short, long, default_value_t = 100)]
//     duration: u64,
// }

// #[derive(Clone, Debug)]
// enum AppError {
//     InvalidWidth(usize),
//     InvalidHeight(usize),
//     SizeOverflow,
//     InvalidProbability(f64),
// }

// impl fmt::Display for AppError {
//     fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
//         match self {
//             AppError::InvalidWidth(width) => write!(f, "Invalid width: {width}"),
//             AppError::InvalidHeight(height) => write!(f, "Invalid height: {height}"),
//             AppError::SizeOverflow => write!(f, "Grid dimensions too large"),
//             AppError::InvalidProbability(p) => write!(f, "Invalid Probability: {p}"),
//         }
//     }
// }

// impl std::error::Error for AppError {}

// mod cell {
//     #[derive(Debug, Hash, Clone, Copy, Eq, PartialEq)]
//     pub enum CellState {
//         Alive,
//         Dead,
//     }

//     pub fn next_state(cell: CellState, neighbours: u8) -> CellState {
//         match cell {
//             CellState::Alive if (2..=3).contains(&neighbours) => CellState::Alive,
//             CellState::Dead if neighbours == 3 => CellState::Alive,
//             _ => CellState::Dead,
//         }
//     }
// }

// mod grid {
//     pub use crate::cell::CellState;
//     use std::fmt;
//     use std::ops::{Index, IndexMut};

//     impl fmt::Display for CellState {
//         fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
//             match self {
//                 CellState::Alive => write!(f, "#"),
//                 CellState::Dead => write!(f, "."),
//             }
//         }
//     }

//     pub struct Grid {
//         cells: Vec<CellState>,
//         width: usize,
//         height: usize,
//     }

//     impl Grid {
//         pub fn new(width: usize, height: usize) -> Self {
//             Grid {
//                 cells: vec![CellState::Dead; width * height],
//                 width,
//                 height,
//             }
//         }

//         pub fn width(&self) -> usize {
//             self.width
//         }

//         pub fn height(&self) -> usize {
//             self.height
//         }

//         pub fn size(&self) -> usize {
//             self.width * self.height
//         }

//         pub fn corner_index(&self) -> (usize, usize) {
//             (self.width - 1, self.height - 1)
//         }

//         pub fn top_left_corner(&mut self) -> CellState {
//             let idx = (0, 0);
//             self[idx]
//         }

//         pub fn top_right_corner(&mut self) -> CellState {
//             let idx = (self.width - 1, 0);
//             self[idx]
//         }

//         pub fn bot_left_corner(&mut self) -> CellState {
//             let idx = (0, self.height - 1);
//             self[idx]
//         }

//         pub fn bot_right_corner(&mut self) -> CellState {
//             let idx = (self.width - 1, self.height - 1);
//             self[idx]
//         }
//     }

//     impl Index<(usize, usize)> for Grid {
//         type Output = CellState;

//         fn index(&self, (x, y): (usize, usize)) -> &Self::Output {
//             // if x >= self.width || y >= self.height {
//             //     &CellState::Dead
//             // } else {
//             &self.cells[x + y * self.width]
//             // }
//         }
//     }

//     impl IndexMut<(usize, usize)> for Grid {
//         fn index_mut(&mut self, (x, y): (usize, usize)) -> &mut Self::Output {
//             &mut self.cells[x + y * self.width]
//         }
//     }

//     impl fmt::Display for Grid {
//         fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
//             for row in self.cells.chunks(self.width) {
//                 for cell in row {
//                     write!(f, "{}", cell)?;
//                 }
//                 writeln!(f)?;
//             }
//             Ok(())
//         }
//     }
// }

// mod sim {
//     use std::collections::HashMap;

//     use rand::RngExt;

//     use crate::grid::{CellState, Grid};
//     use crate::{AppError, cell};

//     pub fn validate_size(
//         actual_width: usize,
//         actual_height: usize,
//         min_width: usize,
//         min_height: usize,
//     ) -> Result<(), AppError> {
//         if actual_width < min_width {
//             return Err(AppError::InvalidWidth(actual_width));
//         }

//         if actual_height < min_height {
//             return Err(AppError::InvalidHeight(actual_height));
//         }

//         actual_width
//             .checked_mul(actual_height)
//             .ok_or(AppError::SizeOverflow)?;
//         Ok(())
//     }

//     pub fn make_random(width: usize, height: usize, probability: f64) -> Result<Grid, AppError> {
//         validate_size(width, height, 1, 1)?;
//         if !probability.is_finite() || !(0.0..=1.0).contains(&probability) {
//             return Err(AppError::InvalidProbability(probability));
//         }

//         let mut rng = rand::rng();
//         let mut grid = Grid::new(width, height);

//         for j in 0..height {
//             for i in 0..width {
//                 if rng.random_bool(probability) {
//                     grid[(i, j)] = CellState::Alive;
//                 }
//             }
//         }
//         Ok(grid)
//     }

//     pub struct Simulation {
//         grid: Grid,
//         neighbours: HashMap<(usize, usize), u8>,
//     }

//     impl Simulation {
//         pub fn new(grid: Grid) -> Result<Simulation, AppError> {
//             Ok(Simulation {
//                 grid,
//                 neighbours: HashMap::new(),
//             })
//         }

//         fn amazing(
//             grid: &Grid,
//             cell: (usize, usize),
//             neighbour_count: &mut HashMap<(usize, usize), u8>,
//             neighbour_idx: &[(usize, usize)],
//         ) {
//             neighbour_count.entry(cell).or_insert(0);
//             if let CellState::Alive = grid[cell] {
//                 for &n in neighbour_idx {
//                     *neighbour_count.entry(n).or_insert(0) += 1;
//                 }
//             }
//         }

//         pub fn grid(&self) -> &Grid {
//             &self.grid
//         }

//         pub fn step(&mut self) {
//             self.neighbours.clear();

//             let width = self.grid.width();
//             let height = self.grid.height();

//             let (x, y) = self.grid.corner_index();

//             // corners
//             Simulation::amazing(
//                 &self.grid,
//                 (0, 0),
//                 &mut self.neighbours,
//                 &[(1, 0), (1, 1), (0, 1)],
//             );

//             Simulation::amazing(
//                 &self.grid,
//                 (x, 0),
//                 &mut self.neighbours,
//                 &[(x - 1, 0), (x - 1, 1), (x, 1)],
//             );

//             Simulation::amazing(
//                 &self.grid,
//                 (0, y),
//                 &mut self.neighbours,
//                 &[(0, y - 1), (1, y - 1), (1, y)],
//             );

//             Simulation::amazing(
//                 &self.grid,
//                 (x, y),
//                 &mut self.neighbours,
//                 &[(x, y - 1), (x - 1, y - 1), (x - 1, y)],
//             );

//             // horizontal edges
//             for i in 1..x {
//                 Simulation::amazing(
//                     &self.grid,
//                     (i, 0),
//                     &mut self.neighbours,
//                     &[(i - 1, 0), (i - 1, 1), (i, 1), (i + 1, 1), (i + 1, 0)],
//                 );

//                 Simulation::amazing(
//                     &self.grid,
//                     (i, y),
//                     &mut self.neighbours,
//                     &[
//                         (i - 1, y),
//                         (i - 1, y - 1),
//                         (i, y - 1),
//                         (i + 1, y - 1),
//                         (i + 1, y),
//                     ],
//                 );
//             }
//             // verticle edges
//             for i in 1..y {
//                 Simulation::amazing(
//                     &self.grid,
//                     (0, i),
//                     &mut self.neighbours,
//                     &[(0, i - 1), (1, i - 1), (1, i), (1, i + 1), (0, i + 1)],
//                 );
//                 Simulation::amazing(
//                     &self.grid,
//                     (x, i),
//                     &mut self.neighbours,
//                     &[
//                         (x, i - 1),
//                         (x - 1, i - 1),
//                         (x - 1, i),
//                         (x - 1, i + 1),
//                         (x, i + 1),
//                     ],
//                 );
//             }

//             // middle
//             for j in 1..y {
//                 for i in 1..x {
//                     Simulation::amazing(
//                         &self.grid,
//                         (i, j),
//                         &mut self.neighbours,
//                         &[
//                             (i - 1, j - 1),
//                             (i + 0, j - 1),
//                             (i + 1, j - 1),
//                             (i - 1, j + 0),
//                             (i + 1, j + 0),
//                             (i - 1, j + 1),
//                             (i + 0, j + 1),
//                             (i + 1, j + 1),
//                         ],
//                     );
//                 }
//             }

//             for (&cell, &count) in &self.neighbours {
//                 self.grid[cell] = cell::next_state(self.grid[cell], count);
//             }
//         }
//     }
// }

// struct Renderer<W: Write> {
//     frame: String,
//     out: W,
// }

// impl<W: Write> Renderer<W> {
//     fn new(mut out: W) -> io::Result<Self> {
//         // clear screen
//         write!(out, "\x1B[2J")?;
//         out.flush()?;
//         Ok(Self {
//             frame: String::new(),
//             out,
//         })
//     }

//     fn render(&mut self, generation: usize, grid: &Grid) -> io::Result<()> {
//         self.frame.clear();
//         self.frame.push_str("\x1B[H");
//         writeln!(self.frame, "Generation {generation}").unwrap();
//         write!(self.frame, "{grid}").unwrap();

//         self.out.write_all(self.frame.as_bytes())?;
//         self.out.flush()
//     }
// }

// fn main() -> Result<(), Box<dyn std::error::Error>> {
//     let args = Cli::parse();
//     let mut grid = match args.subcommand {
//         Mode::Empty(grid_args) => todo!(),
//         Mode::Random { grid, probability } => {
//             sim::make_random(grid.width, grid.height, probability)?
//         }
//         Mode::Block(grid_args) => todo!(),
//         Mode::Blinker(grid_args) => todo!(),
//         Mode::Glider(grid_args) => todo!(),
//     };

//     let mut sim = sim::Simulation::new(grid)?;
//     let mut renderer = Renderer::new(io::stdout().lock())?;
//     renderer.render(0, &sim.grid())?;

//     for i in 1..=args.generations {
//         thread::sleep(Duration::from_millis(args.duration));
//         sim.step();
//         renderer.render(i, &sim.grid())?;
//     }
//     Ok(())
// }

fn main() {
    println!("Hello world");
}
