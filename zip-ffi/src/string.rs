//! Strings that cross the C ABI.

use core::ffi::c_char;
use std::ffi::{CStr, CString};

use crate::status::{ZIP_STATUS_INVALID_UTF8, ZipStatus};

/// An owned UTF-8 string returned to the shell.
///
/// `data` points to `len` bytes followed by a NUL terminator. The receiver
/// owns the buffer and must release it with [`zip_string_free`] exactly once.
#[repr(C)]
#[derive(Debug)]
pub struct ZipString {
    /// NUL-terminated UTF-8 bytes.
    pub data: *mut c_char,
    /// Length in bytes, without the terminator.
    pub len: usize,
}

impl ZipString {
    /// Copies `text` into a shell-owned buffer.
    ///
    /// Returns `None` when `text` holds an interior NUL, which cannot cross
    /// the C ABI.
    pub(crate) fn from_str(text: &str) -> Option<Self> {
        let owned = CString::new(text).ok()?;
        let len = owned.as_bytes().len();
        Some(Self {
            data: owned.into_raw(),
            len,
        })
    }
}

/// Releases a string returned by this library.
///
/// # Safety
///
/// `string` must come from this library and must not be freed more than once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn zip_string_free(string: ZipString) {
    if string.data.is_null() {
        return;
    }
    // SAFETY: the pointer came from `CString::into_raw` in `from_str`, and the
    // caller gives up ownership here.
    drop(unsafe { CString::from_raw(string.data) });
}

/// Borrows a NUL-terminated UTF-8 string handed in by the shell.
///
/// # Safety
///
/// `ptr` must not be null, and it must point to a NUL-terminated string that
/// stays valid while the returned slice is used.
pub(crate) unsafe fn str_from_ptr<'a>(ptr: *const c_char) -> Result<&'a str, ZipStatus> {
    // SAFETY: the caller guarantees a valid NUL-terminated string.
    let text = unsafe { CStr::from_ptr(ptr) };
    text.to_str().map_err(|_| ZIP_STATUS_INVALID_UTF8)
}
