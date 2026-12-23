use std::io::Result;
use std::time::{Duration, Instant};

use crossterm::event::{self, Event, KeyCode, KeyModifiers};
use crossterm::execute;
use crossterm::terminal::{Clear, ClearType, size};

mod bars;
mod render;
mod terminal;

const FRAME: Duration = Duration::from_millis(16);

fn main() -> Result<()> {
  let mut out = terminal::init()?;
  let start = Instant::now();

  loop {
    let (cols, rows) = size()?;
    let levels = fake_levels(render::bar_count(cols), start.elapsed().as_secs_f32());
    render::draw(&mut *out, &levels, rows)?;

    if event::poll(FRAME)? {
      match event::read()? {
        // raw mode: ctrl+c arrives as a key press, not a signal
        Event::Key(key)
          if key.code == KeyCode::Char('q')
            || (key.code == KeyCode::Char('c')
              && key.modifiers.contains(KeyModifiers::CONTROL)) =>
        {
          return Ok(());
        }
        Event::Resize(..) => execute!(*out, Clear(ClearType::All))?,
        _ => {}
      }
    }
  }
}

/// Moving waves to draw until real audio is wired up.
fn fake_levels(count: u16, seconds: f32) -> Vec<f32> {
  (0..count)
    .map(|bar| {
      f32::from(bar)
        .mul_add(0.3, seconds * 3.0)
        .sin()
        .mul_add(0.5, 0.5)
    })
    .collect()
}
