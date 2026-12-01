use crate::Grid;
use color_eyre::Result;
use std::fs::File;
use std::io;
use std::io::BufReader;
use std::io::BufWriter;
use std::io::Write;
use std::path::Path;

pub fn save_grid(grid: &Grid, path: &Path) -> io::Result<()> {
    let mut writer = BufWriter::new(File::create(path)?);
    serde_json::to_writer(&mut writer, grid)?;
    writer.flush()
}

pub fn load_grid(path: &Path) -> Result<Grid> {
    let reader = BufReader::new(File::open(path)?);
    let grid = serde_json::from_reader(reader)?;
    Ok(grid)
}
