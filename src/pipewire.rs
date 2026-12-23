//! Captures `PipeWire`'s samples through the C shim.

use std::ffi::{c_int, c_void};

#[repr(C)]
struct LtCapture {
  _private: [u8; 0],
}

type SamplesFn = unsafe extern "C" fn(*const f32, *mut c_void);

unsafe extern "C" {
  fn lt_capture_new(on_samples: SamplesFn, user: *mut c_void);
  fn lt_capture_run(c: *mut LtCapture) -> c_int;
  fn lt_capture_quit(c: *mut LtCapture);
  fn lt_capture_free(c: *mut LtCapture);
}
