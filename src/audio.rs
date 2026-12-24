//! Where audio samples come from.

pub mod pipewire;

use std::collections::VecDeque;
use std::f32::consts::TAU;
use std::time::Instant;

/// Anything that can supply stereo audio, with samples from -1.0 to 1.0.
pub trait AudioSource {
  /// Samples per second.
  fn sample_rate(&self) -> u32;

  /// Fills `left` and `right`, which are the same length, with the most recent samples, oldest
  /// first. Must not wait for new audio, so drawing never stalls.
  ///
  /// # Errors
  ///
  /// Returns an error if the source has stopped working.
  fn latest(&mut self, left: &mut [f32], right: &mut [f32]) -> anyhow::Result<()>;
}

/// Splits `interleaved` samples (left, right, left, right, ...) into one slice per channel.
pub fn deinterleave(interleaved: &[f32], left: &mut [f32], right: &mut [f32]) {
  interleaved
    .as_chunks::<2>()
    .0
    .iter()
    .zip(left.iter_mut())
    .zip(right.iter_mut())
    .for_each(|((pair, left), right)| {
      let &[l, r] = pair;
      *left = l;
      *right = r;
    });
}

/// A tone sweeping up and down, for trying things out without real audio.
#[allow(dead_code)]
pub struct TestTone {
  start: Instant,
}

impl TestTone {
  #[allow(dead_code)]
  pub fn new() -> Self {
    Self {
      start: Instant::now(),
    }
  }
}

impl AudioSource for TestTone {
  fn sample_rate(&self) -> u32 {
    48_000
  }

  fn latest(&mut self, left: &mut [f32], right: &mut [f32]) -> anyhow::Result<()> {
    // 100 Hz to 6.4 kHz, moving evenly in octaves.
    let seconds = self.start.elapsed().as_secs_f32();
    let hz = 100.0 * (seconds * 0.5).sin().mul_add(3.0, 3.0).exp2();
    let rate = self.sample_rate() as f32;
    for (i, sample) in left.iter_mut().enumerate() {
      *sample = (TAU * hz * i as f32 / rate).sin();
    }
    for (out, &sample) in right.iter_mut().zip(left.iter()) {
      *out = sample;
    }
    Ok(())
  }
}

/// The last `len` samples heard. Live sources deliver small chunks, while the FFT wants a long
/// window. This collects the chunks.
pub struct History {
  samples: VecDeque<f32>,
}

impl History {
  /// Starts out as `len` samples of silence.
  pub fn new(len: usize) -> Self {
    Self {
      samples: std::iter::repeat_n(0.0, len).collect(),
    }
  }

  /// Adds `incoming` as the newest samples and drops the oldest, so the length never changes.
  /// `incoming` may be longer than the history.
  pub fn push(&mut self, incoming: &[f32]) {
    let self_len = self.samples.len();
    let n = incoming.len();
    if n == 0 || self_len == 0 {
      return;
    }
    if n >= self_len {
      self.samples.clear();
      self.samples.extend(incoming.iter().skip(n - self_len));
      return;
    }
    self.samples.extend(incoming.iter());
    self.samples.drain(..n);
  }

  /// Copies the history into `window`, oldest first.
  pub fn copy_to(&self, window: &mut [f32]) {
    for (out, &sample) in window.iter_mut().zip(&self.samples) {
      *out = sample;
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  fn contents(history: &History) -> Vec<f32> {
    history.samples.iter().copied().collect()
  }

  #[test]
  fn channels_are_split() {
    let (mut left, mut right) = ([0.0; 3], [0.0; 3]);
    deinterleave(&[1.0, -1.0, 2.0, -2.0, 3.0, -3.0], &mut left, &mut right);
    assert_eq!(left, [1.0, 2.0, 3.0]);
    assert_eq!(right, [-1.0, -2.0, -3.0]);
  }

  #[test]
  fn history_keeps_the_newest_samples() {
    let mut history = History::new(4);
    history.push(&[1.0, 2.0]);
    assert_eq!(contents(&history), [0.0, 0.0, 1.0, 2.0]);
    history.push(&[3.0, 4.0, 5.0]);
    assert_eq!(contents(&history), [2.0, 3.0, 4.0, 5.0]);
    history.push(&[6.0, 7.0, 8.0, 9.0, 10.0]);
    assert_eq!(contents(&history), [7.0, 8.0, 9.0, 10.0]);
  }
}
