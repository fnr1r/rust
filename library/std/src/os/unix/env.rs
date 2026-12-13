#![stable(feature = "rust1", since = "1.0.0")] // AKA HOW IT SHOULD HAVE BEEN

use core::{
    ffi::{c_char, c_int},
    sync::atomic::{AtomicIsize, AtomicPtr, Ordering},
};

use crate::sys::args::imp::{ARGC, ARGV};

#[stable(feature = "rust1", since = "1.0.0")]
pub fn argc() -> c_int {
    ARGC.load(Ordering::Relaxed) as _
}

#[stable(feature = "rust1", since = "1.0.0")]
pub fn argv() -> *const *const c_char {
    ARGV.load(Ordering::Relaxed) as *const _
}
