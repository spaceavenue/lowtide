//! Dynamic bar behaviour: automatic sensitivity and smoothing.

use crate::spectrum::to_level;

/// Gain change per frame after a bar overshoots, and while none does.
const GAIN_DOWN: f32 = 0.98;
const GAIN_UP: f32 = 1.002;
/// Faster rise used at startup, until the first overshoot.
const GAIN_START: f32 = 1.1;
/// Keeps quiet noise from being amplified without limit (1000 is +60 dB).
const MAX_GAIN: f32 = 1000.0;
/// Magnitudes below this count as silence and leave the gain alone.
const SILENCE: f32 = 0.000_1;

pub struct Dynamics {
  gain: f32,
  starting: bool,
  heights: Vec<f32>,
}

impl Dynamics {
  pub const fn new() -> Self {
    Self {
      gain: 1.0,
      starting: true,
      heights: Vec::new(),
    }
  }

  /// Takes this frame's bar magnitudes and returns the heights to draw.
  pub fn apply(&mut self, magnitudes: &[f32]) -> &[f32] {
    self.heights.resize(magnitudes.len(), 0.0);
    for (height, &magnitude) in self.heights.iter_mut().zip(magnitudes) {
      *height = smooth(*height, to_level(magnitude * self.gain));
    }

    let loudest = magnitudes.iter().copied().fold(0.0, f32::max);
    if loudest * self.gain > 1.0 {
      self.gain *= GAIN_DOWN;
      self.starting = false;
    } else if loudest > SILENCE {
      let step = if self.starting { GAIN_START } else { GAIN_UP };
      self.gain = (self.gain * step).min(MAX_GAIN);
    }
    &self.heights
  }
}

/// Returns a bar's new height, given its height last frame and where it "should be" now. Both are
/// from 0.0 to 1.0. Runs about 60 times a second.
fn smooth(previous: f32, target: f32) -> f32 {
  let delta = target - previous;
  let alpha = (if delta >= 0.0 { 0.6f32 } else { 0.15f32 }).clamp(0.0, 1.0);
  delta.mul_add(alpha, previous)
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn rises_fast_and_falls_gently() {
    assert!(smooth(0.0, 1.0) >= 0.5);
    let falling = smooth(1.0, 0.0);
    assert!(falling > 0.5 && falling < 1.0);
    // Within two seconds of silence the bar is gone from view.
    assert!((0..120).fold(1.0, |height, _| smooth(height, 0.0)) < 0.01);
  }

  #[test]
  fn gain_rises_for_quiet_audio() {
    let mut dynamics = Dynamics::new();
    for _ in 0..600 {
      dynamics.apply(&[0.01]);
    }
    assert!((0.9..1.1).contains(&(0.01 * dynamics.gain)));
  }
}
