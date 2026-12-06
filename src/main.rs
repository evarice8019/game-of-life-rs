mod cell;
mod cli;
mod engine;
mod file;
mod grid;

use clap::Parser;
use cli::Cli;
use cli::Mode;
use color_eyre::Result;
use engine::{Engine, blinker, block, glider, random};
use grid::Grid;
use ratatui::DefaultTerminal;
use ratatui::Frame;
use ratatui::crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind};
use ratatui::layout::Constraint;
use ratatui::layout::Layout;
use ratatui::layout::Rect;
use ratatui::style::Color;
use ratatui::symbols::Marker;
use ratatui::text::Line;
use ratatui::widgets::Block;
use ratatui::widgets::Paragraph;
use ratatui::widgets::Widget;
use ratatui::widgets::canvas;
use ratatui::widgets::canvas::Canvas;
use ratatui::widgets::canvas::Points;
use std::time::Duration;
use std::time::Instant;

struct App {
    engine: Engine,
    exit: bool,
    marker: Marker,
    camera_x: i32,
    camera_y: i32,
    is_running: bool,
    last_tick: Instant,
    tick_rate: Duration,
}

impl App {
    pub fn new(engine: Engine) -> Self {
        let camera_x = i32::try_from(engine.grid().cols() / 2).unwrap_or(0);
        let camera_y = -i32::try_from(engine.grid().rows() / 2).unwrap_or(0);
        Self {
            engine,
            exit: false,
            marker: Marker::HalfBlock,
            camera_x,
            camera_y,
            is_running: false,
            last_tick: Instant::now(),
            tick_rate: Duration::from_millis(100),
        }
    }

    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> Result<()> {
        while !self.exit {
            terminal.draw(|frame| self.render(frame))?;
            self.handle_events()?;

            if self.last_tick.elapsed() >= self.tick_rate {
                self.last_tick = Instant::now();
                if self.is_running {
                    self.engine.step();
                }
            }
        }
        Ok(())
    }

    fn render(&self, frame: &mut Frame) {
        let main = frame.area();
        frame.render_widget(self.canvas(main), main);
    }

    fn compute_bounds(center: i32, pixels: u32) -> [f64; 2] {
        let min = f64::from(center) - f64::from(pixels / 2);
        let max = min + f64::from(pixels) - 1.0;
        [min, max]
    }

    fn canvas(&self, rect: Rect) -> impl Widget + '_ {
        let title_bottom = Line::from(format!(
            "Pause/Start: Enter | Grid: [{}, {}] | Block:[{}, {}] | Generation: {}",
            self.engine.grid().rows(),
            self.engine.grid().cols(),
            rect.width,
            rect.height,
            self.engine.generation()
        ));
        let block = Block::bordered().title_bottom(title_bottom);
        let inside = block.inner(rect);

        let points: Vec<(f64, f64)> = self
            .engine
            .grid()
            .live_cells()
            .map(|(x, y)| (f64::from(x), -f64::from(y)))
            .collect();

        let (rows, cols) = (
            self.engine.grid().rows() as i32,
            self.engine.grid().cols() as i32,
        );

        let x0 = -1;
        let y0 = -rows;
        let x1 = cols;
        let y1 = 1;
        let rect = canvas::Rectangle::new(
            x0.into(),
            y0.into(),
            (x1 - x0).into(),
            (y1 - y0).into(),
            Color::LightBlue,
        );

        Canvas::default()
            .block(block)
            .x_bounds(Self::compute_bounds(self.camera_x, inside.width as u32))
            .y_bounds(Self::compute_bounds(
                self.camera_y,
                inside.height as u32 * 2,
            ))
            .marker(self.marker)
            .paint(move |ctx| {
                ctx.draw(&rect);
                // ctx.layer();
                ctx.draw(&Points {
                    coords: &points,
                    color: Color::Red,
                })
            })
    }

    fn handle_events(&mut self) -> Result<()> {
        let elapsed = self.last_tick.elapsed();
        if event::poll(self.tick_rate.saturating_sub(elapsed))? {
            match event::read()? {
                Event::Key(key_event) if key_event.kind == KeyEventKind::Press => {
                    self.handle_key_event(key_event)
                }
                _ => {}
            }
        }

        Ok(())
    }

    fn handle_key_event(&mut self, key_event: KeyEvent) {
        match key_event.code {
            KeyCode::Char('q') => self.exit(),
            KeyCode::Enter => self.toggle_running(),
            KeyCode::Char('.') => self.cycle_marker(),
            _ => {}
        }
    }

    fn cycle_marker(&mut self) {
        self.marker = match self.marker {
            Marker::Dot => Marker::Block,
            Marker::Block => Marker::Bar,
            Marker::Bar => Marker::Braille,
            Marker::Braille => Marker::HalfBlock,
            Marker::HalfBlock => Marker::Quadrant,
            Marker::Quadrant => Marker::Sextant,
            Marker::Sextant => Marker::Octant,
            Marker::Octant => Marker::Custom('x'),
            Marker::Custom('x') => Marker::Dot,
            _ => unreachable!(),
        }
    }

    fn exit(&mut self) {
        self.exit = true;
    }

    fn toggle_running(&mut self) {
        self.is_running = !self.is_running;
    }
}

fn main() -> Result<()> {
    color_eyre::install()?;
    let args = Cli::parse();

    let grid = match args.mode {
        Mode::Empty(grid) => Grid::new(grid.width, grid.height)?,
        Mode::Random {
            grid,
            probability,
            seed,
        } => random(grid.width, grid.height, probability, seed)?,
        Mode::Block(grid) => block(grid.width, grid.height)?,
        Mode::Blinker(grid) => blinker(grid.width, grid.height)?,
        Mode::Glider(grid) => glider(grid.width, grid.height)?,
        Mode::Load { path } => file::load_grid(&path)?,
    };

    let engine = Engine::new(grid);
    ratatui::run(|terminal| App::new(engine).run(terminal))
}
