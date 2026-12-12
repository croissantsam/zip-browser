//! Engine handles.

use core::ffi::c_char;
use core::ptr;

use zip_engine::Engine;

use crate::callbacks::ZipCallbacks;
use crate::page::ZipPage;
use crate::panic::guard;
use crate::status::{
    ZIP_STATUS_NULL_POINTER, ZIP_STATUS_OK, ZIP_STATUS_PANIC, ZipStatus, write_status,
};
use crate::string::str_from_ptr;

/// An engine owned by the shell.
///
/// The type is opaque to C. Create it with [`zip_engine_create`].
pub struct ZipEngine {
    engine: Engine,
}

impl ZipEngine {
    fn new() -> Self {
        Self {
            engine: Engine::new(),
        }
    }
}

/// Creates an engine.
///
/// Returns null when the allocation fails. Release the handle with
/// [`zip_engine_destroy`].
#[unsafe(no_mangle)]
pub extern "C" fn zip_engine_create() -> *mut ZipEngine {
    guard(|| Box::into_raw(Box::new(ZipEngine::new()))).unwrap_or(ptr::null_mut())
}

/// Releases an engine.
///
/// Pages opened on the engine stay alive until [`crate::zip_page_close`], so
/// the shell closes its pages first.
///
/// # Safety
///
/// `engine` must be null or a handle from [`zip_engine_create`], and it must
/// not be used after this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn zip_engine_destroy(engine: *mut ZipEngine) {
    if engine.is_null() {
        return;
    }
    // SAFETY: the caller gives up the handle that came from `Box::into_raw`.
    let _ = guard(|| drop(unsafe { Box::from_raw(engine) }));
}

/// Opens a page, optionally at `url`.
///
/// A null `url` opens `about:blank`. On success the new page is returned and
/// `out_status` is set to `ZIP_STATUS_OK`; on failure the result is null and
/// `out_status` says why.
///
/// The returned page calls `callbacks` from [`crate::zip_page_navigate`].
///
/// # Safety
///
/// - `engine` must be null or a live handle from [`zip_engine_create`].
/// - `url` must be null or a NUL-terminated UTF-8 string valid for this call.
/// - `out_status` must be null or point to writable memory.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn zip_engine_open_page(
    engine: *mut ZipEngine,
    url: *const c_char,
    callbacks: ZipCallbacks,
    out_status: *mut ZipStatus,
) -> *mut ZipPage {
    let (page, status) = guard(|| {
        // SAFETY: `engine` is null or a live handle by contract.
        let Some(engine) = (unsafe { engine.as_ref() }) else {
            return (ptr::null_mut(), ZIP_STATUS_NULL_POINTER);
        };

        let url = if url.is_null() {
            "about:blank"
        } else {
            // SAFETY: `url` is NUL-terminated by contract.
            match unsafe { str_from_ptr(url) } {
                Ok(url) => url,
                Err(status) => return (ptr::null_mut(), status),
            }
        };

        let page = engine.engine.open_page_at(url);

        let handle = Box::into_raw(Box::new(ZipPage::new(page, callbacks)));
        (handle, ZIP_STATUS_OK)
    })
    .unwrap_or((ptr::null_mut(), ZIP_STATUS_PANIC));

    // SAFETY: `out_status` is null or writable by contract.
    unsafe { write_status(out_status, status) };
    page
}
