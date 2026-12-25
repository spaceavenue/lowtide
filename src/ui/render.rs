//! Draws bar levels to the terminal.

use std::io::{Result, Write};

use crate::csi;
use crate::ui::theme::{BarColor, Theme};

/// Columns per bar, followed by a one column gap.
const BAR_WIDTH: u16 = 3;

/// Fills at or below this fraction of a cell are drawn as empty, hiding faint noise.
const CUTOFF: f32 = 0.0625;

/// How many bars fit across `cols` columns.
pub const fn bar_count(cols: u16) -> u16 {
  cols / (BAR_WIDTH + 1)
}

/// Returns the character for one cell of a bar.
///
/// `level` is the bar's height from 0.0 to 1.0, `row` counts up from the bottom (0 is the lowest
/// row) and `rows` is the screen height.
fn cell_glyph(level: f32, row: u16, rows: u16) -> char {
  let cells = level * f32::from(rows);
  let filled = cells - f32::from(row);

  match filled {
    ..=CUTOFF => ' ',
    CUTOFF..=0.125 => '▁',
    0.125..=0.250 => '▂',
    0.250..=0.375 => '▃',
    0.375..=0.500 => '▄',
    0.500..=0.625 => '▅',
    0.625..=0.750 => '▆',
    0.750..=0.875 => '▇',
    _ => '█',
  }
}

/// What is currently on screen, so unchanged cells can be skipped.
#[derive(Default)]
pub struct Screen {
  cells: Vec<char>,
}

impl Screen {
  /// Forgets everything. Call this after clearing the terminal.
  pub fn reset(&mut self) {
    self.cells.clear();
  }

  /// Records `glyph` at `index` and returns whether it needs to be written.
  fn update(&mut self, index: usize, glyph: char) -> bool {
    if index >= self.cells.len() {
      self.cells.resize(index + 1, '\0');
    }
    self
      .cells
      .get_mut(index)
      .is_some_and(|c| std::mem::replace(c, glyph) != glyph)
  }
}

/// Draws one frame, writing only the cells that `screen` reports as changed.
///
/// # Errors
///
/// Returns an error if writing to the terminal fails.
pub fn draw(
  out: &mut impl Write,
  screen: &mut Screen,
  levels: &[f32],
  rows: u16,
  theme: &Theme,
) -> Result<()> {
  write!(out, csi!("?2026h"))?;
  for row in 0..rows {
    let mut c = if let BarColor::Gradient(gradient) = &theme.foreground {
      let t = f32::from(row) / f32::from((rows - 1).max(1));
      Some(gradient.sample(t))
    } else {
      None
    };
    for (bar, &level) in (0u16..).zip(levels) {
      let glyph = cell_glyph(level, row, rows);
      let index = usize::from(row) * levels.len() + usize::from(bar);
      if !screen.update(index, glyph) {
        continue;
      }
      if let Some(c) = c.take() {
        c.write_fg(out)?;
      }
      let m_col = bar * (BAR_WIDTH + 1) + 1;
      let m_row = rows - 1 - row + 1;
      write!(out, csi!("{};{}H"), m_row, m_col)?;
      for _ in 0..BAR_WIDTH {
        write!(out, "{glyph}")?;
      }
    }
  }
  write!(out, csi!("?2026l"))?;
  out.flush()
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn screen_reports_only_changes() {
    let mut screen = Screen::default();
    assert!(screen.update(3, '█'));
    assert!(!screen.update(3, '█'));
    assert!(screen.update(3, ' '));
    screen.reset();
    assert!(screen.update(3, ' '));
  }

  #[test]
  fn glyph_matches_fill() {
    assert_eq!(cell_glyph(0.0, 0, 4), ' ');
    assert_eq!(cell_glyph(0.01, 0, 4), ' ');
    assert_eq!(cell_glyph(1.0, 3, 4), '█');
    // 0.625 of 4 rows is two and a half cells.
    assert_eq!(cell_glyph(0.625, 1, 4), '█');
    assert_eq!(cell_glyph(0.625, 2, 4), '▄');
    assert_eq!(cell_glyph(0.625, 3, 4), ' ');
  }
}
