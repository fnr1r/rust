#![unstable(feature = "unix_args", issue = "none")]

use core::ffi::{c_char, c_int};

use crate::sys::args::imp as sys;

#[unstable(feature = "unix_args", issue = "none")]
pub fn argc() -> c_int {
    sys::argc() as _
}

#[unstable(feature = "unix_args", issue = "none")]
pub fn argv() -> *const *const c_char {
    sys::argv() as _
}
