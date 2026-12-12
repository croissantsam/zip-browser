//! Checks the C ABI from the outside, the way the shell uses it.

use core::ffi::{CStr, c_void};
use core::ptr;
use std::ffi::CString;
use std::sync::Mutex;

use zip_ffi::{
    ZIP_ABI_VERSION, ZIP_STATUS_INVALID_URL, ZIP_STATUS_NULL_POINTER, ZIP_STATUS_OK, ZipCallbacks,
    ZipPage, ZipString, zip_abi_version, zip_engine_create, zip_engine_destroy,
    zip_engine_open_page, zip_page_can_go_back, zip_page_can_go_forward, zip_page_close,
    zip_page_go_back, zip_page_go_forward, zip_page_navigate, zip_page_reload, zip_page_source,
    zip_page_title, zip_page_url, zip_string_free, zip_version,
};

fn c(text: &str) -> CString {
    CString::new(text).expect("no interior nul")
}

fn empty_string() -> ZipString {
    ZipString {
        data: ptr::null_mut(),
        len: 0,
    }
}

/// Copies a returned string and releases the buffer.
fn take(string: ZipString) -> String {
    assert!(!string.data.is_null(), "owned string must not be null");
    let bytes = unsafe { std::slice::from_raw_parts(string.data.cast::<u8>(), string.len) };
    let text = String::from_utf8(bytes.to_vec()).expect("utf-8");
    unsafe { zip_string_free(string) };
    text
}

fn url_of(page: *const ZipPage) -> String {
    let mut out = empty_string();
    assert_eq!(unsafe { zip_page_url(page, &mut out) }, ZIP_STATUS_OK);
    take(out)
}

#[test]
fn version_matches_the_abi() {
    assert_eq!(zip_abi_version(), ZIP_ABI_VERSION);
    let version = unsafe { CStr::from_ptr(zip_version()) };
    assert_eq!(version.to_str().expect("utf-8"), env!("CARGO_PKG_VERSION"));
}

#[test]
fn new_page_shows_the_empty_document() {
    let engine = zip_engine_create();
    assert!(!engine.is_null());

    let mut status = ZIP_STATUS_OK;
    let page =
        unsafe { zip_engine_open_page(engine, ptr::null(), ZipCallbacks::none(), &mut status) };
    assert_eq!(status, ZIP_STATUS_OK);
    assert!(!page.is_null());

    assert_eq!(url_of(page), "about:blank");

    let mut title = empty_string();
    assert_eq!(unsafe { zip_page_title(page, &mut title) }, ZIP_STATUS_OK);
    assert_eq!(take(title), "");

    let mut source = empty_string();
    assert_eq!(unsafe { zip_page_source(page, &mut source) }, ZIP_STATUS_OK);
    assert!(take(source).contains("<html>"));

    unsafe { zip_page_close(page) };
    unsafe { zip_engine_destroy(engine) };
}

#[test]
fn open_page_accepts_a_url() {
    let engine = zip_engine_create();
    let url = c("https://example.com/");
    let mut status = ZIP_STATUS_OK;
    let page =
        unsafe { zip_engine_open_page(engine, url.as_ptr(), ZipCallbacks::none(), &mut status) };
    assert_eq!(status, ZIP_STATUS_OK);
    assert_eq!(url_of(page), "https://example.com/");

    unsafe { zip_page_close(page) };
    unsafe { zip_engine_destroy(engine) };
}

extern "C" fn on_url_changed(user_data: *mut c_void, url: ZipString) {
    let text = take(url);
    // SAFETY: the test passes a pointer to a live Mutex as user_data.
    let seen = unsafe { &*(user_data as *const Mutex<Vec<String>>) };
    if let Ok(mut list) = seen.lock() {
        list.push(text);
    }
}

#[test]
fn navigate_updates_the_url_and_notifies_the_shell() {
    let seen = Mutex::new(Vec::<String>::new());
    let callbacks = ZipCallbacks {
        user_data: ptr::from_ref(&seen).cast_mut().cast(),
        url_changed: Some(on_url_changed),
    };

    let engine = zip_engine_create();
    let mut status = ZIP_STATUS_OK;
    let page = unsafe { zip_engine_open_page(engine, ptr::null(), callbacks, &mut status) };
    assert_eq!(status, ZIP_STATUS_OK);

    let url = c("https://example.com/");
    assert_eq!(
        unsafe { zip_page_navigate(page, url.as_ptr()) },
        ZIP_STATUS_OK
    );
    assert_eq!(url_of(page), "https://example.com/");

    assert_eq!(unsafe { zip_page_go_back(page) }, ZIP_STATUS_OK);
    assert_eq!(url_of(page), "about:blank");

    assert_eq!(
        seen.lock().expect("lock").as_slice(),
        [
            "https://example.com/".to_string(),
            "about:blank".to_string(),
        ]
    );

    unsafe { zip_page_close(page) };
    unsafe { zip_engine_destroy(engine) };
}

#[test]
fn history_moves_the_page() {
    let engine = zip_engine_create();
    let mut status = ZIP_STATUS_OK;
    let page =
        unsafe { zip_engine_open_page(engine, ptr::null(), ZipCallbacks::none(), &mut status) };
    assert!(!unsafe { zip_page_can_go_back(page) });
    assert!(!unsafe { zip_page_can_go_forward(page) });

    let url = c("https://example.com/");
    assert_eq!(
        unsafe { zip_page_navigate(page, url.as_ptr()) },
        ZIP_STATUS_OK
    );
    assert!(unsafe { zip_page_can_go_back(page) });

    assert_eq!(unsafe { zip_page_go_back(page) }, ZIP_STATUS_OK);
    assert_eq!(url_of(page), "about:blank");
    assert!(unsafe { zip_page_can_go_forward(page) });

    assert_eq!(unsafe { zip_page_go_forward(page) }, ZIP_STATUS_OK);
    assert_eq!(url_of(page), "https://example.com/");

    assert_eq!(unsafe { zip_page_reload(page) }, ZIP_STATUS_OK);
    assert_eq!(url_of(page), "https://example.com/");

    unsafe { zip_page_close(page) };
    unsafe { zip_engine_destroy(engine) };
}

#[test]
fn a_page_opened_at_a_url_has_no_back_entry() {
    let engine = zip_engine_create();
    let url = c("https://example.com/start");
    let mut status = ZIP_STATUS_OK;
    let page =
        unsafe { zip_engine_open_page(engine, url.as_ptr(), ZipCallbacks::none(), &mut status) };
    assert_eq!(status, ZIP_STATUS_OK);
    assert_eq!(url_of(page), "https://example.com/start");
    assert!(!unsafe { zip_page_can_go_back(page) });

    unsafe { zip_page_close(page) };
    unsafe { zip_engine_destroy(engine) };
}

#[test]
fn null_page_history_calls_are_safe() {
    assert!(!unsafe { zip_page_can_go_back(ptr::null()) });
    assert!(!unsafe { zip_page_can_go_forward(ptr::null()) });
    assert_eq!(
        unsafe { zip_page_go_back(ptr::null_mut()) },
        ZIP_STATUS_NULL_POINTER
    );
    assert_eq!(
        unsafe { zip_page_go_forward(ptr::null_mut()) },
        ZIP_STATUS_NULL_POINTER
    );
    assert_eq!(
        unsafe { zip_page_reload(ptr::null_mut()) },
        ZIP_STATUS_NULL_POINTER
    );
}

#[test]
fn null_handles_report_errors() {
    let mut out = empty_string();
    assert_eq!(
        unsafe { zip_page_url(ptr::null(), &mut out) },
        ZIP_STATUS_NULL_POINTER
    );

    let url = c("https://example.com/");
    assert_eq!(
        unsafe { zip_page_navigate(ptr::null_mut(), url.as_ptr()) },
        ZIP_STATUS_NULL_POINTER
    );

    let mut status = ZIP_STATUS_OK;
    let page = unsafe {
        zip_engine_open_page(
            ptr::null_mut(),
            ptr::null(),
            ZipCallbacks::none(),
            &mut status,
        )
    };
    assert!(page.is_null());
    assert_eq!(status, ZIP_STATUS_NULL_POINTER);
}

#[test]
fn empty_url_is_rejected() {
    let engine = zip_engine_create();
    let mut status = ZIP_STATUS_OK;
    let page =
        unsafe { zip_engine_open_page(engine, ptr::null(), ZipCallbacks::none(), &mut status) };

    let empty = c("");
    assert_eq!(
        unsafe { zip_page_navigate(page, empty.as_ptr()) },
        ZIP_STATUS_INVALID_URL
    );
    assert_eq!(url_of(page), "about:blank");

    unsafe { zip_page_close(page) };
    unsafe { zip_engine_destroy(engine) };
}

#[test]
fn closing_null_handles_is_safe() {
    unsafe { zip_page_close(ptr::null_mut()) };
    unsafe { zip_engine_destroy(ptr::null_mut()) };
}
