//! Dynamic bar behaviour: automatic sensitivity and smoothing.

const MAX_GAIN: f32 = 1000.0;
const SILENCE: f32 = 0.000_1;

#[derive(Clone, Copy, Default)]
struct Bar {
  peak: f32,
  fall: f32,
  prev: f32,
  mem: f32,
}

pub struct Dynamics {
  fps: f32,
  noise_reduction: f32,
  gain: f32,
  starting: bool,
  bars: Vec<Bar>,
  heights: Vec<f32>,
}

impl Dynamics {
  pub const fn new(fps: f32, noise_reduction: f32) -> Self {
    Self {
      fps,
      noise_reduction,
      gain: 1.0,
      starting: true,
      bars: Vec::new(),
      heights: Vec::new(),
    }
  }

  /// Takes this frame's bar magnitudes and returns the heights to draw.
  pub fn apply(&mut self, magnitudes: &[f32]) -> &[f32] {
    let rate = 66.0 / self.fps;
    let gravity = rate.powf(2.5) * 2.0 / self.noise_reduction;
    let keep = self.noise_reduction / rate.powf(0.1);
    let mut overshoot = false;

    self.bars.resize(magnitudes.len(), Bar::default());
    self.heights.resize(magnitudes.len(), 0.0);

    for ((bar, height), &magnitude) in self
      .bars
      .iter_mut()
      .zip(self.heights.iter_mut())
      .zip(magnitudes)
    {
      let mut value = magnitude * self.gain;
      if value < bar.prev {
        value = (bar.peak * ((bar.fall * bar.fall).mul_add(-gravity, 1.0))).max(0.0);
        bar.fall += 0.028;
      } else {
        bar.peak = value;
        bar.fall = 0.0;
      }
      bar.prev = value;
      bar.mem = bar.mem.mul_add(keep, value);
      overshoot |= bar.mem > 1.0;
      *height = bar.mem.min(1.0);
    }

    if overshoot {
      self.gain *= 0.02f32.mul_add(-rate, 1.0);
      self.starting = false;
    } else if magnitudes.iter().any(|&m| m > SILENCE) {
      self.gain *= 0.001f32.mul_add(rate, 1.0);
      if self.starting {
        self.gain *= 0.1f32.mul_add(rate, 1.0);
      }
      self.gain = self.gain.min(MAX_GAIN);
    }
    &self.heights
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn gain_rises_for_quiet_audio() {
    let mut dynamics = Dynamics::new(60.0, 0.77);
    for _ in 0..600 {
      dynamics.apply(&[0.01]);
    }
    assert!((0.2..0.3).contains(&(0.01 * dynamics.gain)));
  }
}
