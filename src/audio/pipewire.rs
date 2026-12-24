//! Captures `PipeWire`'s samples through the C shim.

use std::ffi::{c_int, c_void};
use std::ptr::NonNull;
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::JoinHandle;

use anyhow::{Context, Result, bail};

use crate::audio::{AudioSource, History, deinterleave};

#[repr(C)]
struct LtCapture {
  _private: [u8; 0],
}

#[derive(Clone, Copy)]
struct Handle(NonNull<LtCapture>);

impl Handle {
  fn run(self) {
    unsafe { lt_capture_run(self.0.as_ptr()) };
  }
}

unsafe impl Send for Handle {}

type SamplesFn = unsafe extern "C" fn(*const f32, usize, *mut c_void);

unsafe extern "C" {
  fn lt_capture_new(on_samples: SamplesFn, user: *mut c_void, rate: u32) -> *mut LtCapture;
  fn lt_capture_run(c: *mut LtCapture) -> c_int;
  fn lt_capture_quit(c: *mut LtCapture);
  fn lt_capture_free(c: *mut LtCapture);
}

unsafe extern "C" fn on_samples(samples: *const f32, count: usize, user: *mut c_void) {
  let incoming = unsafe { std::slice::from_raw_parts(samples, count) };
  let history = user.cast::<Mutex<History>>();
  unsafe { &*history }
    .lock()
    .unwrap_or_else(PoisonError::into_inner)
    .push(incoming);
}

pub struct PipeWire {
  lt_capture: *mut LtCapture,
  thread: Option<JoinHandle<()>>,
  history: Arc<Mutex<History>>,
  frames: Vec<f32>,
  sample_rate: u32,
}

impl PipeWire {
  /// Starts capturing, keeping the last `len` samples of each channel.
  pub fn new(len: usize, sample_rate: u32) -> Result<Self> {
    let history = Arc::new(Mutex::new(History::new(len * 2)));
    let lt_capture = unsafe {
      lt_capture_new(
        on_samples,
        Arc::as_ptr(&history).cast::<c_void>().cast_mut(),
        sample_rate,
      )
    };

    let handle = Handle(NonNull::new(lt_capture).context("failed to create capture struct")?);
    let thread = Some(std::thread::spawn(move || handle.run()));

    Ok(Self {
      lt_capture,
      thread,
      history,
      frames: vec![0.0; len * 2],
      sample_rate,
    })
  }
}

impl AudioSource for PipeWire {
  fn sample_rate(&self) -> u32 {
    self.sample_rate
  }

  fn latest(&mut self, left: &mut [f32], right: &mut [f32]) -> Result<()> {
    if let Some(thread) = &self.thread {
      if thread.is_finished() {
        bail!("thread already finished");
      }
      self
        .history
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .copy_to(&mut self.frames);
      deinterleave(&self.frames, left, right);
    }
    Ok(())
  }
}

impl Drop for PipeWire {
  fn drop(&mut self) {
    unsafe { lt_capture_quit(self.lt_capture) };
    if let Some(thread) = self.thread.take() {
      let _ = thread.join();
    }
    unsafe { lt_capture_free(self.lt_capture) };
  }
}
