//! Command line flags.

use std::ffi::OsStr;
use std::fmt::Display;
use std::num::{NonZeroU16, NonZeroUsize};
use std::ops::RangeInclusive;
use std::path::PathBuf;
use std::str::FromStr;

use anyhow::{Context, Result, bail};
use lexopt::Arg::{Long, Short};

use crate::config::Config;
use crate::ui::theme::{BarColor, Rgb};

#[rustfmt::skip] // shut.

const HELP: &str = concat!(
"lowtide ", env!("CARGO_PKG_VERSION"), "\n",
env!("CARGO_PKG_DESCRIPTION"), "\n\n",
"Project home page: https://github.com/spaceavenue/lowtide\n\n",

"Usage: lowtide [OPTIONS]

Options:
  -c, --config <CONFIG>          Config file to use
      --fps <FPS>                Frames per second
      --fft-size <SIZE>          Samples per FFT
      --sample-rate <RATE>       Samples captured per second
      --low-hz <HZ>              Lowest frequency shown
      --high-hz <HZ>             Highest frequency shown
      --noise-reduction <VALUE>  Bar smoothing
      --fg <HEX>                 Foreground color
      --bg <HEX>                 Background color
  -h, --help                     Print help
  -V, --version                  Print version"
);

const VERSION: &str = concat!("lowtide ", env!("CARGO_PKG_VERSION"));

fn print_and_exit(msg: &str) -> ! {
  use std::io::Write;
  let _ = writeln!(std::io::stdout(), "{msg}");
  std::process::exit(0)
}

#[derive(Debug, Default)]
pub struct Args {
  /// Config file to use.
  pub config: Option<PathBuf>,
  fps: Option<u16>,
  fft_size: Option<u16>,
  sample_rate: Option<u32>,
  low_hz: Option<u16>,
  high_hz: Option<u16>,
  noise_reduction: Option<u16>,
  fg: Option<Rgb>,
  bg: Option<Rgb>,
}

/// Parse CLI arguments.
///
/// # Errors
///
/// Returns an error for an unknown argument, or a missing or invalid value.
pub fn parse() -> Result<Args> {
  let mut parser = lexopt::Parser::from_env();
  let mut parsed = Args::default();

  while let Some(arg) = parser.next()? {
    match arg {
      Short('h') | Long("help") => print_and_exit(HELP),
      Short('V') | Long("version") => print_and_exit(VERSION),
      Short('c') | Long("config") => parsed.config = Some(parser.value()?.into()),
      Long("fps") => parsed.fps = Some(number("fps", &parser.value()?, 1..=240)?),
      Long("fft-size") => parsed.fft_size = Some(number("fft-size", &parser.value()?, 256..=8192)?),
      Long("sample-rate") => {
        parsed.sample_rate = Some(number("sample-rate", &parser.value()?, 44_100..=192_000)?);
      },
      Long("low-hz") => parsed.low_hz = Some(number("low-hz", &parser.value()?, 1..=24_000)?),
      Long("high-hz") => parsed.high_hz = Some(number("high-hz", &parser.value()?, 1..=24_000)?),
      Long("noise-reduction") => {
        parsed.noise_reduction = Some(number("noise-reduction", &parser.value()?, 1..=99)?);
      },
      Long("fg") => parsed.fg = Some(color("fg", &parser.value()?)?),
      Long("bg") => parsed.bg = Some(color("bg", &parser.value()?)?),
      flag => bail!("{}, try --help", flag.unexpected()),
    }
  }
  Ok(parsed)
}

fn number<T>(flag: &str, value: &OsStr, range: RangeInclusive<T>) -> Result<T>
where
  T: FromStr + PartialOrd + Display,
{
  value
    .to_str()
    .and_then(|t| t.parse::<T>().ok())
    .and_then(|v| range.contains(&v).then_some(v))
    .with_context(|| {
      format!(
        "{flag} must be an integer within range {}..{}",
        range.start(),
        range.end()
      )
    })
}

fn color(flag: &str, value: &OsStr) -> Result<Rgb> {
  value
    .to_str()
    .and_then(|text| text.parse().ok())
    .with_context(|| format!("{flag} needs a `#rrggbb` color, got `{}`", value.display()))
}

impl Args {
  /// Apply CLI flags on top of `config`.
  pub fn apply(&self, config: &mut Config) {
    if let Some(fps) = self.fps {
      config.fps = NonZeroU16::new(fps).unwrap_or(NonZeroU16::MIN);
    }
    if let Some(fft_size) = self.fft_size {
      config.fft_size = NonZeroUsize::new(fft_size.into()).unwrap_or(NonZeroUsize::MIN);
    }
    if let Some(sample_rate) = self.sample_rate {
      config.sample_rate = sample_rate;
    }
    if let Some(hz) = self.low_hz {
      config.low_hz = f32::from(hz);
    }
    if let Some(hz) = self.high_hz {
      config.high_hz = f32::from(hz);
    }
    if let Some(percent) = self.noise_reduction {
      config.noise_reduction = f32::from(percent) / 100.0;
    }
    if let Some(fg) = self.fg {
      config.theme.foreground = BarColor::Solid(fg);
    }
    if let Some(bg) = self.bg {
      config.theme.background = Some(bg);
    }
  }
}
