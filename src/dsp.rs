//! Everything between captured audio and bar heights.

use crate::audio::AudioSource;
use crate::audio::pipewire::PipeWire;
use crate::config::Config;
use crate::dsp::dynamics::Dynamics;
use crate::dsp::spectrum::Spectrum;

pub mod bars;
pub mod dynamics;
pub mod spectrum;

pub struct Processor {
  source: Box<dyn AudioSource>,
  spectrum: Spectrum,
  dynamics: Dynamics,
  left: Vec<f32>,
  right: Vec<f32>,
  bin_hz: f32,
  low_hz: f32,
  high_hz: f32,
  edges: Vec<f32>,
}

impl Processor {
  /// Starts capturing audio.
  ///
  /// # Errors
  ///
  /// Returns an error if the audio source cannot be set up.
  pub fn new(config: &Config) -> anyhow::Result<Self> {
    let source = Box::new(PipeWire::new(config.fft_size.get(), config.sample_rate)?);
    let bin_hz = source.sample_rate() as f32 / config.fft_size.get() as f32;
    Ok(Self {
      source,
      spectrum: Spectrum::new(config.fft_size.get()),
      dynamics: Dynamics::new(f32::from(config.fps.get()), config.noise_reduction),
      left: vec![0.0; config.fft_size.get()],
      right: vec![0.0; config.fft_size.get()],
      bin_hz,
      low_hz: config.low_hz,
      high_hz: config.high_hz,
      edges: Vec::new(),
    })
  }

  /// Returns this frame's bar heights: the left channel mirrored, then the right.
  ///
  /// # Errors
  ///
  /// Returns an error if the audio source has stopped working.
  pub fn process(&mut self, bars_per_channel: usize) -> anyhow::Result<&[f32]> {
    self.source.latest(&mut self.left, &mut self.right)?;
    self.update_edges(bars_per_channel);

    // mirrored like cava. bass in the middle, treble at both sides
    let mut mirrored =
      bars::bar_levels(self.spectrum.process(&self.left), self.bin_hz, &self.edges);
    mirrored.reverse();
    mirrored.extend(bars::bar_levels(
      self.spectrum.process(&self.right),
      self.bin_hz,
      &self.edges,
    ));
    Ok(self.dynamics.apply(&mirrored))
  }

  /// Makes `self.edges` match the number of bars on screen.
  fn update_edges(&mut self, bars_per_channel: usize) {
    if self.edges.len() == bars_per_channel + 1 {
      return;
    }
    self.edges = bars::band_edges(bars_per_channel, self.low_hz, self.high_hz);
    bars::separate_edges(&mut self.edges, self.bin_hz);
  }
}
