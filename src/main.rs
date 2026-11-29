mod cell;
mod cli;
mod grid;
mod sim;

use clap::Parser;
use cli::Cli;
use cli::Mode;
use grid::Grid;
use sim::{blinker, block, glider, random};
use std::fmt::Write as _;
use std::io;
use std::io::Write;
use std::thread;
use std::time::Duration;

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
