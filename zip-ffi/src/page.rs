//! Page handles.

use core::ffi::c_char;

use zip_engine::Page;

use crate::callbacks::ZipCallbacks;
use crate::panic::guard;
use crate::status::{
    ZIP_STATUS_INVALID_URL, ZIP_STATUS_INVALID_UTF8, ZIP_STATUS_NULL_POINTER, ZIP_STATUS_OK,
    ZIP_STATUS_PANIC, ZipStatus,
};
use crate::string::{ZipString, str_from_ptr};

/// A page owned by the shell.
///
/// The type is opaque to C. Open it with [`crate::zip_engine_open_page`] and
/// release it with [`zip_page_close`].
pub struct ZipPage {
    page: Page,
    callbacks: ZipCallbacks,
}

impl ZipPage {
    pub(crate) fn new(page: Page, callbacks: ZipCallbacks) -> Self {
        Self { page, callbacks }
    }

    fn notify_url_changed(&self) {
        let Some(callback) = self.callbacks.url_changed else {
            return;
        };
        let Some(url) = ZipString::from_str(self.page.url()) else {
            return;
        };
        callback(self.callbacks.user_data, url);
    }
}

/// Copies `text` into `out`.
///
/// # Safety
///
/// `out` must not be null and must point to writable memory.
unsafe fn write_string(out: *mut ZipString, text: &str) -> ZipStatus {
    let Some(string) = ZipString::from_str(text) else {
        return ZIP_STATUS_INVALID_UTF8;
    };
    // SAFETY: `out` is writable by contract.
    unsafe { *out = string };
    ZIP_STATUS_OK
}

/// Closes a page and releases everything it owns.
///
/// # Safety
///
/// `page` must be null or a handle from [`crate::zip_engine_open_page`], and it
/// must not be used after this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn zip_page_close(page: *mut ZipPage) {
    if page.is_null() {
        return;
    }
    // SAFETY: the caller gives up the handle that came from `Box::into_raw`.
    let _ = guard(|| drop(unsafe { Box::from_raw(page) }));
}

/// Copies the page URL into `out_url`.
///
/// `out_url` is untouched on error; zero it before the call.
///
/// # Safety
///
/// - `page` must be null or a live handle from [`crate::zip_engine_open_page`].
/// - `out_url` must be null or point to writable memory.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn zip_page_url(page: *const ZipPage, out_url: *mut ZipString) -> ZipStatus {
    guard(|| {
        if out_url.is_null() {
            return ZIP_STATUS_NULL_POINTER;
        }
        // SAFETY: `page` is null or a live handle by contract.
        let Some(page) = (unsafe { page.as_ref() }) else {
            return ZIP_STATUS_NULL_POINTER;
        };
        // SAFETY: `out_url` is not null and writable by contract.
        unsafe { write_string(out_url, page.page.url()) }
    })
    .unwrap_or(ZIP_STATUS_PANIC)
}

/// Copies the page title into `out_title`.
///
/// `out_title` is untouched on error; zero it before the call.
///
/// # Safety
///
/// - `page` must be null or a live handle from [`crate::zip_engine_open_page`].
/// - `out_title` must be null or point to writable memory.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn zip_page_title(
    page: *const ZipPage,
    out_title: *mut ZipString,
) -> ZipStatus {
    guard(|| {
        if out_title.is_null() {
            return ZIP_STATUS_NULL_POINTER;
        }
        // SAFETY: `page` is null or a live handle by contract.
        let Some(page) = (unsafe { page.as_ref() }) else {
            return ZIP_STATUS_NULL_POINTER;
        };
        // SAFETY: `out_title` is not null and writable by contract.
        unsafe { write_string(out_title, page.page.title()) }
    })
    .unwrap_or(ZIP_STATUS_PANIC)
}

/// Copies the page source into `out_source`.
///
/// The source is a copy, not a view of engine memory. `out_source` is
/// untouched on error; zero it before the call.
///
/// # Safety
///
/// - `page` must be null or a live handle from [`crate::zip_engine_open_page`].
/// - `out_source` must be null or point to writable memory.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn zip_page_source(
    page: *const ZipPage,
    out_source: *mut ZipString,
) -> ZipStatus {
    guard(|| {
        if out_source.is_null() {
            return ZIP_STATUS_NULL_POINTER;
        }
        // SAFETY: `page` is null or a live handle by contract.
        let Some(page) = (unsafe { page.as_ref() }) else {
            return ZIP_STATUS_NULL_POINTER;
        };
        // SAFETY: `out_source` is not null and writable by contract.
        unsafe { write_string(out_source, page.page.source()) }
    })
    .unwrap_or(ZIP_STATUS_PANIC)
}

/// Returns `true` when the page has an older history entry.
///
/// # Safety
///
/// `page` must be null or a live handle from [`crate::zip_engine_open_page`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn zip_page_can_go_back(page: *const ZipPage) -> bool {
    guard(|| {
        // SAFETY: `page` is null or a live handle by contract.
        let Some(page) = (unsafe { page.as_ref() }) else {
            return false;
        };
        page.page.can_go_back()
    })
    .unwrap_or(false)
}

/// Returns `true` when the page has a newer history entry.
///
/// # Safety
///
/// `page` must be null or a live handle from [`crate::zip_engine_open_page`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn zip_page_can_go_forward(page: *const ZipPage) -> bool {
    guard(|| {
        // SAFETY: `page` is null or a live handle by contract.
        let Some(page) = (unsafe { page.as_ref() }) else {
            return false;
        };
        page.page.can_go_forward()
    })
    .unwrap_or(false)
}

/// Moves the page back one history entry and notifies the shell.
///
/// Returns `ZIP_STATUS_OK` and changes nothing when there is no older entry.
/// Drive the control from [`zip_page_can_go_back`].
///
/// # Safety
///
/// `page` must be null or a live handle from [`crate::zip_engine_open_page`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn zip_page_go_back(page: *mut ZipPage) -> ZipStatus {
    guard(|| {
        // SAFETY: `page` is null or a live handle by contract.
        let Some(page) = (unsafe { page.as_mut() }) else {
            return ZIP_STATUS_NULL_POINTER;
        };
        if page.page.go_back() {
            page.notify_url_changed();
        }
        ZIP_STATUS_OK
    })
    .unwrap_or(ZIP_STATUS_PANIC)
}

/// Moves the page forward one history entry and notifies the shell.
///
/// Returns `ZIP_STATUS_OK` and changes nothing when there is no newer entry.
/// Drive the control from [`zip_page_can_go_forward`].
///
/// # Safety
///
/// `page` must be null or a live handle from [`crate::zip_engine_open_page`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn zip_page_go_forward(page: *mut ZipPage) -> ZipStatus {
    guard(|| {
        // SAFETY: `page` is null or a live handle by contract.
        let Some(page) = (unsafe { page.as_mut() }) else {
            return ZIP_STATUS_NULL_POINTER;
        };
        if page.page.go_forward() {
            page.notify_url_changed();
        }
        ZIP_STATUS_OK
    })
    .unwrap_or(ZIP_STATUS_PANIC)
}

/// Reloads the current document.
///
/// The URL does not change, so the shell gets no notification.
///
/// # Safety
///
/// `page` must be null or a live handle from [`crate::zip_engine_open_page`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn zip_page_reload(page: *mut ZipPage) -> ZipStatus {
    guard(|| {
        // SAFETY: `page` is null or a live handle by contract.
        let Some(page) = (unsafe { page.as_mut() }) else {
            return ZIP_STATUS_NULL_POINTER;
        };
        page.page.reload();
        ZIP_STATUS_OK
    })
    .unwrap_or(ZIP_STATUS_PANIC)
}

/// Navigates the page to `url` and notifies the shell.
///
/// # Safety
///
/// - `page` must be null or a live handle from [`crate::zip_engine_open_page`].
/// - `url` must be null or a NUL-terminated UTF-8 string valid for this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn zip_page_navigate(page: *mut ZipPage, url: *const c_char) -> ZipStatus {
    guard(|| {
        if url.is_null() {
            return ZIP_STATUS_NULL_POINTER;
        }
        // SAFETY: `page` is null or a live handle by contract.
        let Some(page) = (unsafe { page.as_mut() }) else {
            return ZIP_STATUS_NULL_POINTER;
        };
        // SAFETY: `url` is not null and NUL-terminated by contract.
        let url = match unsafe { str_from_ptr(url) } {
            Ok(url) => url,
            Err(status) => return status,
        };
        if url.is_empty() {
            return ZIP_STATUS_INVALID_URL;
        }

        page.page.navigate(url);
        page.notify_url_changed();
        ZIP_STATUS_OK
    })
    .unwrap_or(ZIP_STATUS_PANIC)
}
