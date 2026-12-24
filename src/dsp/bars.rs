//! Turns FFT output into bars on screen.

/// Returns `num_bars + 1` frequencies in Hz, rising from `low_hz` to `high_hz`. Bar `i` covers the
/// range `edges[i]..edges[i + 1]`.
///
/// Expects `num_bars > 0` and `0 < low_hz < high_hz`.
pub fn band_edges(num_bars: usize, low_hz: f32, high_hz: f32) -> Vec<f32> {
  // math courtesy of `cava`.
  let num_edges = num_bars + 1;
  // frequency constant to distribute bars across frequency band
  let freq_const = (low_hz / high_hz).log10() / ((1.0 / (num_edges as f32)) - 1.0);

  (0..num_edges)
    .map(|edge| {
      let bar_dist_coeff =
        ((edge as f32 + 1.0) / num_edges as f32).mul_add(freq_const, -freq_const);
      high_hz * 10.0f32.powf(bar_dist_coeff)
    })
    .collect::<Vec<f32>>()
}

/// Moves edges up where needed so that every bar is at least `bin_hz` wide, and no two bars end up
/// reading the same FFT bin.
pub fn separate_edges(edges: &mut [f32], bin_hz: f32) {
  let mut floor = 0.0f32;
  for edge in edges {
    *edge = edge.max(floor);
    floor = *edge + bin_hz;
  }
}

/// Averages the FFT magnitudes that fall inside each bar's frequency range. `magnitudes[k]` is the
/// strength at `k * bin_hz`.
pub fn bar_levels(magnitudes: &[f32], bin_hz: f32, edges: &[f32]) -> Vec<f32> {
  edges
    .windows(2)
    .map(|edge| {
      let high = edge.get(1).copied().unwrap_or(0.0);
      let last = magnitudes.len().saturating_sub(1);
      let start = ((edge.first().unwrap_or(&0.0f32) / bin_hz) as usize).min(last);
      // narrow bass bars can be thinner than one bin. always take at least one
      let end = ((edge.get(1).unwrap_or(&0.0f32) / bin_hz) as usize).clamp(start + 1, last + 1);
      let mean = magnitudes
        .get(start..end)
        .map_or(0.0, |bins| bins.iter().sum::<f32>() / bins.len() as f32);
      mean * (high / 1000.0).powf(0.85) // treble bias
    })
    .collect()
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn narrow_bars_are_widened() {
    let mut edges = [50.0, 54.0, 58.0, 63.0, 200.0];
    separate_edges(&mut edges, 10.0);
    assert_eq!(edges, [50.0, 60.0, 70.0, 80.0, 200.0]);
  }

  #[test]
  fn edges_span_range_in_order() {
    let edges = band_edges(16, 50.0, 10_000.0);
    assert_eq!(edges.len(), 17);
    assert!((edges[0] - 50.0).abs() < 0.1);
    assert!((edges[16] - 10_000.0).abs() < 1.0);
    assert!(edges.windows(2).all(|w| w[0] < w[1]));
  }
}
