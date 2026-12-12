//! Stable C ABI for the native shell.
//!
//! The Swift shell owns windows, menus and input. It forwards commands here
//! and shows the state this crate reports. HTML, CSS, DOM, layout and
//! rendering stay in Rust; no browser behavior lives on the Swift side.
//!
//! # Handles
//!
//! [`ZipEngine`] and [`ZipPage`] are opaque to C. Create them with
//! [`zip_engine_create`] and [`zip_engine_open_page`], and release them with
//! [`zip_engine_destroy`] and [`zip_page_close`].
//!
//! # Strings
//!
//! Functions that return text fill a [`ZipString`] with an owned,
//! NUL-terminated UTF-8 buffer. The caller must release it with
//! [`zip_string_free`] exactly once. [`zip_version`] returns static storage
//! instead; never free that pointer.
//!
//! # Threading
//!
//! Handles are not synchronized. The shell calls the ABI from one thread, the
//! thread that owns the page.
//!
//! # Errors
//!
//! Fallible functions return a `zip_status`. `ZIP_STATUS_OK` is 0, so callers
//! can test the result against zero. A panic inside Rust is caught at every
//! entry point and reported as `ZIP_STATUS_PANIC`; the C ABI never unwinds.

#![deny(unsafe_op_in_unsafe_fn)]

mod callbacks;
mod engine;
mod page;
mod panic;
mod status;
mod string;

pub use callbacks::{ZipCallbacks, ZipUrlChangedFn};
pub use engine::{ZipEngine, zip_engine_create, zip_engine_destroy, zip_engine_open_page};
pub use page::{
    ZipPage, zip_page_can_go_back, zip_page_can_go_forward, zip_page_close, zip_page_go_back,
    zip_page_go_forward, zip_page_navigate, zip_page_reload, zip_page_source, zip_page_title,
    zip_page_url,
};
pub use status::{
    ZIP_STATUS_INVALID_URL, ZIP_STATUS_INVALID_UTF8, ZIP_STATUS_NULL_POINTER, ZIP_STATUS_OK,
    ZIP_STATUS_PANIC, ZipStatus,
};
pub use string::{ZipString, zip_string_free};

use core::ffi::c_char;
use std::ffi::CString;
use std::sync::OnceLock;

/// Layout version of this C ABI.
///
/// Bump it when a function signature or a struct layout changes.
pub const ZIP_ABI_VERSION: u32 = 2;

/// Returns [`ZIP_ABI_VERSION`].
#[unsafe(no_mangle)]
pub extern "C" fn zip_abi_version() -> u32 {
    ZIP_ABI_VERSION
}

/// Returns the library version as a static, NUL-terminated UTF-8 string.
///
/// The caller must not free the result. The pointer stays valid for the whole
/// process lifetime.
#[unsafe(no_mangle)]
pub extern "C" fn zip_version() -> *const c_char {
    static VERSION: OnceLock<CString> = OnceLock::new();
    let version =
        VERSION.get_or_init(|| CString::new(env!("CARGO_PKG_VERSION")).unwrap_or_default());
    version.as_ptr()
}
