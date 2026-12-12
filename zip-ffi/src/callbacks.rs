//! Shell callbacks.
//!
//! A page notifies the shell through C function pointers. The shell passes one
//! opaque `user_data` pointer and gets it back on every call, so it can recover
//! its own state without global variables.

use core::ffi::c_void;
use core::ptr;

use crate::string::ZipString;

/// Called after a navigation with the new page URL.
///
/// The callee owns `url` and must call [`crate::zip_string_free`] on it.
pub type ZipUrlChangedFn = Option<extern "C" fn(user_data: *mut c_void, url: ZipString)>;

/// Callbacks the shell installs on a page.
///
/// A null function pointer means "no callback". This crate never dereferences
/// `user_data`; it only hands it back to the shell.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZipCallbacks {
    /// Opaque pointer passed back to every callback.
    pub user_data: *mut c_void,
    /// URL notification, called from [`crate::zip_page_navigate`].
    pub url_changed: ZipUrlChangedFn,
}

impl ZipCallbacks {
    /// Returns callbacks that do nothing.
    pub const fn none() -> Self {
        Self {
            user_data: ptr::null_mut(),
            url_changed: None,
        }
    }
}

impl Default for ZipCallbacks {
    fn default() -> Self {
        Self::none()
    }
}
