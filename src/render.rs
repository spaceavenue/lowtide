//! Draws bar levels to the terminal.

use std::io::{Result, Write};

use crossterm::cursor::MoveTo;
use crossterm::queue;
use crossterm::style::Print;
use crossterm::terminal::{BeginSynchronizedUpdate, EndSynchronizedUpdate};

/// Columns per bar, followed by a one column gap.
const BAR_WIDTH: u16 = 2;

/// How many bars fit across `cols` columns.
pub const fn bar_count(cols: u16) -> u16 {
  cols / (BAR_WIDTH + 1)
}

/// Returns the character for one cell of a bar.
///
/// `level` is the bar's height from 0.0 to 1.0, `row` counts up from the
/// bottom (0 is the lowest row) and `rows` is the screen height.
fn cell_glyph(level: f32, row: u16, rows: u16) -> char {
  let cells = level * f32::from(rows);
  let filled = cells - f32::from(row);

  match filled {
    ..=0.0 => ' ',
    0.0..=0.125 => '▁',
    0.125..=0.250 => '▂',
    0.250..=0.375 => '▃',
    0.375..=0.500 => '▄',
    0.500..=0.625 => '▅',
    0.625..=0.750 => '▆',
    0.750..=0.875 => '▇',
    _ => '█',
  }
}

/// Draws one whole frame. Every bar cell is rewritten, so no clear is needed.
///
/// # Errors
///
/// Returns an error if writing to the terminal fails.
pub fn draw(out: &mut impl Write, levels: &[f32], rows: u16) -> Result<()> {
  queue!(out, BeginSynchronizedUpdate)?;
  for row in 0..rows {
    queue!(out, MoveTo(0, rows - 1 - row))?;
    for &level in levels {
      let glyph = cell_glyph(level, row, rows);
      for _ in 0..BAR_WIDTH {
        queue!(out, Print(glyph))?;
      }
      queue!(out, Print(' '))?;
    }
  }
  queue!(out, EndSynchronizedUpdate)?;
  out.flush()
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn glyph_matches_fill() {
    assert_eq!(cell_glyph(0.0, 0, 4), ' ');
    assert_eq!(cell_glyph(1.0, 3, 4), '█');
    // 0.625 of 4 rows is two and a half cells.
    assert_eq!(cell_glyph(0.625, 1, 4), '█');
    assert_eq!(cell_glyph(0.625, 2, 4), '▄');
    assert_eq!(cell_glyph(0.625, 3, 4), ' ');
  }
}
