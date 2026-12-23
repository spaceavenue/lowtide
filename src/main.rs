use std::io::Result;
use std::time::Duration;

use crossterm::event::{self, Event, KeyCode, KeyModifiers};
use crossterm::execute;
use crossterm::terminal::{Clear, ClearType, size};

use crate::source::AudioSource;

mod bars;
mod pipewire;
mod render;
mod source;
mod spectrum;
mod terminal;

const FRAME: Duration = Duration::from_millis(16);
const FFT_SIZE: usize = 4096;

fn main() -> Result<()> {
  let mut out = terminal::init()?;
  let mut source = source::TestTone::new();
  let mut samples = vec![0.0; FFT_SIZE];
  let mut screen = render::Screen::default();
  let mut spectrum = spectrum::Spectrum::new(FFT_SIZE);

  loop {
    let (cols, rows) = size()?;
    source.latest(&mut samples)?;
    let magnitudes = spectrum.process(&samples);
    let edges = bars::band_edges(usize::from(render::bar_count(cols)), 50.0, 10_000.0);
    #[allow(clippy::cast_precision_loss)]
    let bin_hz = source.sample_rate() as f32 / FFT_SIZE as f32;
    let levels: Vec<f32> = bars::bar_levels(magnitudes, bin_hz, &edges)
      .into_iter()
      .map(spectrum::to_level)
      .collect();
    render::draw(&mut *out, &mut screen, &levels, rows)?;

    if event::poll(FRAME)? {
      match event::read()? {
        // raw mode: ctrl+c arrives as a key press, not a signal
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
    }
  }
}
