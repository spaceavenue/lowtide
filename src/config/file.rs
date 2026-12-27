//! Settings from the config file.

use std::fmt::Display;
use std::num::{NonZeroU16, NonZeroUsize};
use std::ops::RangeInclusive;

use crate::config::Config;
use crate::config::toml::{Entry, Table, TomlError};
use crate::ui::theme::{BarColor, Gradient, Rgb};

const KEYS: &[&str] = &[
  "fps",
  "fft-size",
  "sample-rate",
  "low-hz",
  "high-hz",
  "noise-reduction",
  "theme.foreground",
  "theme.background",
  "theme.gradient",
];

const fn bad(line: usize, msg: String) -> TomlError {
  TomlError { line, msg }
}

fn range<T>(key: &str, e: &Entry, range: RangeInclusive<T>) -> Result<T, TomlError>
where
  T: TryFrom<i64> + PartialOrd + Display,
{
  let n = e
    .value
    .num()
    .ok_or_else(|| bad(e.line, format!("`{key}` must be an integer")))?;
  T::try_from(n)
    .ok()
    .filter(|n| range.contains(n))
    .ok_or_else(|| {
      let (lo, hi) = (range.start(), range.end());
      bad(e.line, format!("`{key}` must be between {lo} and {hi}"))
    })
}

fn color(key: &str, e: &Entry) -> Result<Rgb, TomlError> {
  e.value
    .str()
    .ok_or_else(|| bad(e.line, format!("`{key}` must be a string")))?
    .parse()
    .map_err(|err| bad(e.line, format!("`{key}`: {err}")))
}

#[cold]
#[inline(never)]
fn unknown_key(key: &str, line: usize) -> TomlError {
  let valid = KEYS.join(", ");
  bad(line, format!("unknown key `{key}`; valid keys: {valid}"))
}

/// Apply options from the parsed config file.
pub fn apply(config: &mut Config, table: &Table) -> Result<(), TomlError> {
  let mut entries: Vec<_> = table.iter().collect();
  entries.sort_by_key(|(_, e)| e.line);
  let mut fg_line: Option<usize> = None;
  let mut gradient_pairs: Vec<(&str, Rgb)> = Vec::new();
  let mut gradient_line: Option<usize> = None;

  for (key, e) in entries {
    match key.as_str() {
      "fps" => {
        config.fps = NonZeroU16::new(range(key, e, 1..=240)?).unwrap_or(NonZeroU16::MIN);
      },
      "fft-size" => {
        config.fft_size =
          NonZeroUsize::new(range(key, e, 256..=8192)?).unwrap_or(NonZeroUsize::MIN);
      },
      "sample-rate" => config.sample_rate = range(key, e, 44_000..=192_000u32)?,
      "low-hz" => config.low_hz = f32::from(range(key, e, 1..=24_000u16)?),
      "high-hz" => config.high_hz = f32::from(range(key, e, 1..=24_000u16)?),
      "noise-reduction" => {
        config.noise_reduction = f32::from(range(key, e, 1..=99u16)?) / 100.0;
      },
      "theme.foreground" => {
        fg_line = Some(e.line);
        config.theme.foreground = BarColor::Solid(color(key, e)?);
      },
      "theme.background" => config.theme.background = Some(color(key, e)?),
      _ if let Some(gradient) = key.strip_prefix("theme.gradient.") => {
        let color = color(key, e)?;
        gradient_line.get_or_insert(e.line);
        gradient_pairs.push((gradient, color));
      },
      _ => return Err(unknown_key(key, e.line)),
    }
  }
  if !gradient_pairs.is_empty() {
    if let Some(line) = fg_line {
      return Err(bad(
        gradient_line.unwrap_or(1),
        format!("cannot set both `[gradient]` and `foreground` (set on line {line})"),
      ));
    }
    config.theme.foreground =
      BarColor::Gradient(Gradient::from_pairs(gradient_pairs).ok_or_else(|| {
        bad(
          gradient_line.unwrap_or(1),
          "invalid gradient: requires `start`, `end`, and optional `mid-<n>` keys".into(),
        )
      })?);
  }
  Ok(())
}
