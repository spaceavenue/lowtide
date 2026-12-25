//! Command line flags.

use std::num::{NonZeroU16, NonZeroUsize};
use std::path::PathBuf;

use clap::{Parser, value_parser};

use crate::config::Config;
use crate::ui::theme::{BarColor, Rgb};

#[derive(Parser)]
#[command(version, about, author)]
pub struct Args {
  /// Config file to use
  #[arg(short, long)]
  pub config: Option<PathBuf>,
  /// Frames per second
  #[arg(long, value_parser = value_parser!(u16).range(1..=240))]
  fps: Option<u16>,
  /// Samples per FFT. A power of two is recommended to keep it fast.
  #[arg(long, value_parser = value_parser!(u16).range(256..=8192))]
  fft_size: Option<u16>,
  /// Samples captured per second.
  #[arg(long, value_parser = value_parser!(u32).range(44000..=192000))]
  sample_rate: Option<u32>,
  /// Lowest frequency shown, in Hz
  #[arg(long, value_parser = value_parser!(u16).range(1..=24_000))]
  low_hz: Option<u16>,
  /// Highest frequency shown, in Hz
  #[arg(long, value_parser = value_parser!(u16).range(1..=24_000))]
  high_hz: Option<u16>,
  /// Smoothing, from 1 (more lively) to 99 (smoother)
  #[arg(long, value_parser = value_parser!(u16).range(1..=99))]
  noise_reduction: Option<u16>,
  /// Foreground color as a hex value
  #[arg(long, value_name = "HEX")]
  fg: Option<Rgb>,
  /// Background color as a hex value
  #[arg(long, value_name = "HEX")]
  bg: Option<Rgb>,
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
