#![allow(dead_code)]

use std::io::{Result, Stdout, stdout};
use std::mem::DropGuard;

use crossterm::terminal::{
  EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode,
};
use crossterm::{cursor, execute};

/// Enter raw mode and alternate screen.
///
/// # Errors
///
/// Returns an error if enabling raw mode or switching to alternate screen fails.
pub fn init() -> Result<DropGuard<Stdout, fn(Stdout)>> {
  enable_raw_mode()?;

  let mut guard: DropGuard<Stdout, fn(Stdout)> = DropGuard::new(stdout(), |mut stdout| {
    let _ = restore_terminal(&mut stdout);
  });

  execute!(guard, EnterAlternateScreen, cursor::Hide)?;

  // panic hook to restore terminal on panic
  let default_panic = std::panic::take_hook();
  std::panic::set_hook(Box::new(move |info| {
    let _ = restore_terminal(&mut stdout());
    default_panic(info);
  }));

  Ok(guard)
}

fn restore_terminal(stdout: &mut Stdout) -> Result<()> {
  let res = execute!(stdout, LeaveAlternateScreen, cursor::Show);
  disable_raw_mode()?;
  res
}
