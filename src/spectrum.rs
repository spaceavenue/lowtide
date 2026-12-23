//! Turns audio samples into frequency magnitudes.
#![allow(clippy::cast_precision_loss)]

use std::f32::consts::TAU;
use std::sync::Arc;

use realfft::num_complex::Complex;
use realfft::{RealFftPlanner, RealToComplex};

const FLOOR_DB: f32 = -60.0;

pub struct Spectrum {
  fft: Arc<dyn RealToComplex<f32>>,
  window: Vec<f32>,
  input: Vec<f32>,
  output: Vec<Complex<f32>>,
  scratch: Vec<Complex<f32>>,
  magnitudes: Vec<f32>,
}

impl Spectrum {
  /// Plans an FFT over `size` samples.
  pub fn new(size: usize) -> Self {
    let fft = RealFftPlanner::new().plan_fft_forward(size);
    // Hann window. fades both ends to zero so tones don't smear across bins
    let window = (0..size)
      .map(|i| 0.5f32.mul_add(-(TAU * i as f32 / size as f32).cos(), 0.5))
      .collect();
    let input = fft.make_input_vec();
    let output = fft.make_output_vec();
    let scratch = fft.make_scratch_vec();
    let magnitudes = vec![0.0; output.len()];
    Self {
      fft,
      window,
      input,
      output,
      scratch,
      magnitudes,
    }
  }

  /// Returns one magnitude per bin. A full volume sine on a bin reads about 1.0.
  pub fn process(&mut self, samples: &[f32]) -> &[f32] {
    for ((input, sample), window) in self.input.iter_mut().zip(samples).zip(&self.window) {
      *input = sample * window;
    }
    // only fails on wrong buffer lengths. the plan made all three
    let _ = self
      .fft
      .process_with_scratch(&mut self.input, &mut self.output, &mut self.scratch);

    let scale = 2.0 / self.window.iter().sum::<f32>();
    for (magnitude, bin) in self.magnitudes.iter_mut().zip(&self.output) {
      *magnitude = bin.norm() * scale;
    }
    &self.magnitudes
  }
}

/// Converts a magnitude (0.0 is silence, 1.0 is full volume) to a bar height from 0.0 to 1.0.
pub fn to_level(magnitude: f32) -> f32 {
  (20.0f32.mul_add(magnitude.log10(), -FLOOR_DB) / (-FLOOR_DB)).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn tone_peaks_in_its_bin() {
    let samples: Vec<f32> = (0..4096)
      .map(|i| (TAU * 40.0 * i as f32 / 4096.0).sin())
      .collect();
    let mut spectrum = Spectrum::new(4096);
    let magnitudes = spectrum.process(&samples);
    let peak = magnitudes
      .iter()
      .enumerate()
      .max_by(|a, b| a.1.total_cmp(b.1));
    assert!(peak.is_some_and(|(bin, m)| bin == 40 && (m - 1.0).abs() < 0.01));
  }

  #[test]
  fn quiet_sounds_stay_visible() {
    assert!(to_level(0.0) <= 0.0);
    assert!(to_level(1.0) >= 1.0);
    // 1% of full volume should still be a clearly visible bar.
    assert!(to_level(0.01) > 0.2);
  }
}
