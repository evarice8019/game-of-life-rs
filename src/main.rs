use clap::{Args, Parser, Subcommand};
use std::{
    fmt,
    fmt::Write as _,
    io::{self, Write},
    path::PathBuf,
    thread,
    time::Duration,
};

use grid::Grid;
use sim::{blinker, block, glider, random};

mod grid;
mod sim;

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
