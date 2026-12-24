//! Every tunable value, with its default.

use std::time::Duration;

pub struct Config {
  /// Frames drawn per second.
  pub fps: u16,
  /// Samples per FFT. A power of two keeps it fast.
  pub fft_size: usize,
  /// Samples captured per second.
  pub sample_rate: u32,
  /// Lowest and highest frequency shown, in Hz.
  pub low_hz: f32,
  pub high_hz: f32,
  /// From 0.0 to 1.0. Higher is smoother and slower.
  pub noise_reduction: f32,
}

impl Config {
  /// How long each frame lasts.
  pub fn frame(&self) -> Duration {
    Duration::from_secs(1) / u32::from(self.fps)
  }
}

impl Default for Config {
  fn default() -> Self {
    Self {
      fps: 60,
      fft_size: 4096,
      sample_rate: 48_000,
      low_hz: 50.0,
      high_hz: 10_000.0,
      noise_reduction: 0.77,
    }
  }
}
