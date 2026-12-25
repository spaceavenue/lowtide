use std::io::{Stdout, Write as _, stdin, stdout};
use std::mem::DropGuard;
use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use anyhow::Result;
use rustix::event::{PollFd, PollFlags, Timespec, poll};
use rustix::io::{read, retry_on_intr};
use rustix::termios::{OptionalActions, Termios, tcgetattr, tcgetwinsize, tcsetattr};

static PRIOR_MODE: Mutex<Option<Termios>> = Mutex::new(None);

#[macro_export]
macro_rules! csi {
    ($( $l:expr ),*) => { concat!("\x1B[", $( $l ),*) };
}

fn enable_raw_mode() -> Result<()> {
  let mut original_mode = PRIOR_MODE.lock().unwrap_or_else(PoisonError::into_inner);
  if original_mode.is_some() {
    return Ok(());
  }

  let mut ios = tcgetattr(stdout())?;
  let orig = ios.clone();
  ios.make_raw();
  tcsetattr(stdout(), OptionalActions::Now, &ios)?;
  *original_mode = Some(orig);
  drop(original_mode);
  Ok(())
}

fn disable_raw_mode() -> Result<()> {
  let mut original_mode = PRIOR_MODE.lock().unwrap_or_else(PoisonError::into_inner);
  if let Some(orig) = original_mode.as_ref() {
    tcsetattr(stdout(), OptionalActions::Now, orig)?;
    *original_mode = None;
    drop(original_mode);
  }
  Ok(())
}

pub fn size() -> Result<(u16, u16)> {
  let size = tcgetwinsize(stdout())?;
  Ok((size.ws_col, size.ws_row))
}

pub fn read_input(timeout: Duration, buf: &mut [u8]) -> Result<usize> {
  let stdin = stdin();
  let mut fds = [PollFd::new(&stdin, PollFlags::IN)];
  let timeout = Some(&Timespec::try_from(timeout).unwrap_or_default());
  if retry_on_intr(|| poll(&mut fds, timeout))? == 0 {
    return Ok(0);
  }
  Ok(retry_on_intr(|| read(&stdin, &mut *buf))?)
}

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

  write!(guard, "{}", concat!(csi!("?1049h"), csi!("?25l")))?;
  guard.flush()?;

  // panic hook to restore terminal on panic
  let default_panic = std::panic::take_hook();
  std::panic::set_hook(Box::new(move |info| {
    let _ = restore_terminal(&mut stdout());
    default_panic(info);
  }));

  Ok(guard)
}

fn restore_terminal(stdout: &mut Stdout) -> Result<()> {
  let res = write!(
    stdout,
    "{}",
    concat!(csi!("0m"), csi!("?1049l"), csi!("?25h"))
  );
  disable_raw_mode()?;
  stdout.flush()?;
  res?;
  Ok(())
}
