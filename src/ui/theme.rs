use std::io::Write;
use std::str::FromStr;

use crate::csi;

#[derive(Default)]
pub struct Theme {
  pub foreground: BarColor,
  pub background: Option<Rgb>,
}

impl Theme {
  pub fn apply_base<W: Write>(&self, out: &mut W) -> std::io::Result<()> {
    if let BarColor::Solid(fg) = &self.foreground {
      fg.write_fg(out)?;
    }
    if let Some(bg) = self.background {
      bg.write_bg(out)?;
    }
    Ok(())
  }
}

#[derive(Clone, Default)]
pub enum BarColor {
  #[default]
  Terminal,
  Solid(Rgb),
  Gradient(Gradient),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rgb {
  r: u8,
  g: u8,
  b: u8,
}

impl Rgb {
  /// holy larp
  fn larp(self, target: Self, t: f32) -> Self {
    let t = t.clamp(0.0, 1.0);
    let mix = |a: u8, b: u8| -> u8 {
      (f32::from(b) - f32::from(a))
        .mul_add(t, f32::from(a))
        .round()
        .clamp(0.0, 255.0) as u8
    };
    Self {
      r: mix(self.r, target.r),
      g: mix(self.g, target.g),
      b: mix(self.b, target.b),
    }
  }

  pub fn write_fg<W: Write>(self, out: &mut W) -> std::io::Result<()> {
    write!(out, csi!("38;2;{};{};{}m"), self.r, self.g, self.b)
  }

  pub fn write_bg<W: Write>(self, out: &mut W) -> std::io::Result<()> {
    write!(out, csi!("48;2;{};{};{}m"), self.r, self.g, self.b)
  }
}

impl FromStr for Rgb {
  type Err = &'static str;

  fn from_str(s: &str) -> Result<Self, Self::Err> {
    let hex = s
      .strip_prefix('#')
      .filter(|h| h.len() == 6 && h.bytes().all(|b| b.is_ascii_hexdigit()))
      .ok_or("expected a `#rrggbb` hex color")?;

    let [_, r, g, b] = u32::from_str_radix(hex, 16)
      .map_err(|_| "expected a `#rrggbb` hex color")?
      .to_be_bytes();

    Ok(Self { r, g, b })
  }
}

#[derive(Clone)]
pub struct Gradient(Vec<Rgb>);

impl Gradient {
  pub fn from_pairs<'a>(pairs: impl IntoIterator<Item = (&'a str, Rgb)>) -> Option<Self> {
    let mut start = None;
    let mut end = None;
    let mut mids = Vec::new();

    for (key, color) in pairs {
      match key {
        "start" => start = Some(color),
        "end" => end = Some(color),
        _ => {
          let idx_str = key.strip_prefix("mid-")?;
          let idx = idx_str.parse::<usize>().ok()?;
          mids.push((idx, color));
        },
      }
    }
    let start = start?;
    let end = end?;
    mids.sort_by_key(|(k, _)| *k);

    let mut stops = Vec::with_capacity(mids.len() + 2);
    stops.push(start);
    stops.extend(mids.into_iter().map(|(_, c)| c));
    stops.push(end);

    Some(Self(stops))
  }

  pub fn sample(&self, t: f32) -> Rgb {
    let t = t.clamp(0.0, 1.0);
    let segments = (self.0.len() - 1) as f32;
    let scaled = t * segments;

    let idx = (scaled.floor() as usize).min(self.0.len() - 2);
    let local_t = scaled - idx as f32;
    let Some(&[a, b]) = self.0.windows(2).nth(idx) else {
      return Rgb::default();
    };
    a.larp(b, local_t)
  }
}
