use std::env;
use std::io::ErrorKind;
use std::num::{NonZeroU16, NonZeroUsize};
use std::path::PathBuf;
use std::time::Duration;

use anyhow::{Context, Result, anyhow, ensure};

use crate::ui::theme::Theme;

mod cli;
mod file;
mod toml;

pub struct Config {
  /// Frames drawn per second.
  pub fps: NonZeroU16,
  /// Samples per FFT. A power of two keeps it fast.
  pub fft_size: NonZeroUsize,
  /// Samples captured per second.
  pub sample_rate: u32,
  /// Lowest and highest frequency shown, in Hz.
  pub low_hz: f32,
  pub high_hz: f32,
  /// From 0.0 to 1.0. Higher is smoother and slower.
  pub noise_reduction: f32,
  /// Theme.
  pub theme: Theme,
}

/// Builds the settings.
///
/// # Errors
///
/// Returns an error if the file cannot be read or a value is not allowed.
pub fn load() -> Result<Config> {
  let args = cli::parse()?;
  let mut config = Config::default();

  if let Some(path) = args.config.clone().or_else(default_config_path) {
    match std::fs::read_to_string(&path) {
      Ok(text) => {
        let table = toml::parse(&text).map_err(|e| anyhow!("{}: {e}", path.display()))?;
        file::apply(&mut config, &table).map_err(|e| anyhow!("{}: {e}", path.display()))?;
      },
      Err(e) if e.kind() == ErrorKind::NotFound && args.config.is_none() => {},
      Err(e) => return Err(e).with_context(|| format!("cannot read {}", path.display())),
    }
  }

  args.apply(&mut config);
  config.validate()?;
  Ok(config)
}

/// `$XDG_CONFIG_HOME/lowtide/config.toml`, falling back to `~/.config`.
fn default_config_path() -> Option<PathBuf> {
  let base = env::var_os("XDG_CONFIG_HOME")
    .filter(|v| !v.is_empty())
    .map(PathBuf::from)
    .or_else(|| env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))?;
  Some(base.join("lowtide/config.toml"))
}

impl Config {
  fn validate(&self) -> Result<()> {
    ensure!(
      self.low_hz < self.high_hz,
      "low-hz must be less than high-hz!"
    );
    ensure!(
      self.high_hz < self.sample_rate as f32 / 2.0,
      "high-hz must be less than half of sample-rate!"
    );
    Ok(())
  }

  /// How long each frame lasts.
  pub fn frame(&self) -> Duration {
    Duration::from_secs(1) / u32::from(self.fps.get())
  }
}

impl Default for Config {
  fn default() -> Self {
    Self {
      fps: NonZeroU16::new(60).unwrap_or(NonZeroU16::MIN),
      fft_size: NonZeroUsize::new(4096).unwrap_or(NonZeroUsize::MIN),
      sample_rate: 48_000,
      low_hz: 50.0,
      high_hz: 10_000.0,
      noise_reduction: 0.77,
      theme: Theme::default(),
    }
  }
}
