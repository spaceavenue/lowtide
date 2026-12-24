mod audio;
mod config;
mod dsp;
mod ui;

use std::time::Instant;

use crossterm::event::{self, Event, KeyCode, KeyModifiers};
use crossterm::execute;
use crossterm::terminal::{Clear, ClearType, size};

use crate::config::Config;
use crate::dsp::Processor;
use crate::ui::{render, terminal};

fn main() -> anyhow::Result<()> {
  let config = Config::default();
  let mut out = terminal::init()?;
  let mut screen = render::Screen::default();
  let mut processor = Processor::new(&config)?;

  loop {
    let deadline = Instant::now() + config.frame();
    let (cols, rows) = size()?;
    let levels = processor.process(usize::from(render::bar_count(cols) / 2))?;
    render::draw(&mut *out, &mut screen, levels, rows)?;

    // handle input until the frame is over. done so key presses don't speed up the animation
    while event::poll(deadline.saturating_duration_since(Instant::now()))? {
      match event::read()? {
        Event::Key(key)
          if key.code == KeyCode::Char('q')
            || (key.code == KeyCode::Char('c')
              && key.modifiers.contains(KeyModifiers::CONTROL)) =>
        {
          return Ok(());
        },
        Event::Resize(..) => {
          execute!(*out, Clear(ClearType::All))?;
          screen.reset();
        },
        _ => {},
      }
      if Instant::now() >= deadline {
        break;
      }
    }
  }
}
