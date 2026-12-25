mod audio;
mod config;
mod dsp;
mod ui;

use std::io::{BufWriter, Write, stdout};
use std::time::Instant;

use anyhow::Result;

use crate::dsp::Processor;
use crate::ui::render::Screen;
use crate::ui::terminal::{read_input, size};
use crate::ui::{render, terminal};

fn main() -> Result<()> {
  // before the terminal changes, so --help and errors print normally
  let config = config::load()?;
  let _guard = terminal::init()?;
  let mut out = BufWriter::with_capacity(1 << 16, stdout());
  let mut input = [0u8; 64];
  let mut screen = Screen::default();
  let mut processor = Processor::new(&config)?;
  let mut last_size = (0, 0);

  config.theme.apply_base(&mut out)?;

  loop {
    let deadline = Instant::now() + config.frame();
    let size = size()?;
    if last_size != size {
      write!(out, csi!("2J"))?;
      screen.reset();
      last_size = size;
    }
    let (cols, rows) = size;
    let levels = processor.process(usize::from(render::bar_count(cols) / 2))?;
    render::draw(&mut out, &mut screen, levels, rows, &config.theme)?;

    while Instant::now() < deadline {
      let read = read_input(
        deadline.saturating_duration_since(Instant::now()),
        &mut input,
      )?;
      if input.iter().take(read).any(|&b| b == 0x03 || b == b'q') {
        return Ok(());
      }
    }
  }
}
