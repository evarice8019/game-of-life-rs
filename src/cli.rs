use clap::Args;
use clap::Parser;
use clap::Subcommand;
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    pub mode: Mode,

    /// Number of generations to simulate
    #[arg(short, long, default_value_t = 100, global = true)]
    pub generations: usize,

    /// Step duration in milliseconds
    #[arg(short, long, default_value_t = 100, global = true)]
    pub duration: u64,

    /// Saves the final grid to a file
    #[arg(long, global = true)]
    pub save: Option<PathBuf>,
}

#[derive(Args, Debug)]
pub struct GridArgs {
    /// Grid width
    #[arg(default_value_t = 25)]
    pub width: usize,
    /// Grid height
    #[arg(default_value_t = 25)]
    pub height: usize,
}

#[derive(Subcommand, Debug)]
pub enum Mode {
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
