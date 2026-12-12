//! Status codes shared with the shell.

/// Status code returned by fallible C ABI functions.
///
/// The values are part of the C ABI. Do not renumber them.
pub type ZipStatus = u32;

/// The call succeeded and a result was written.
pub const ZIP_STATUS_OK: ZipStatus = 0;

/// A required pointer argument was null.
pub const ZIP_STATUS_NULL_POINTER: ZipStatus = 1;

/// A string argument or a stored value was not valid UTF-8.
pub const ZIP_STATUS_INVALID_UTF8: ZipStatus = 2;

/// A URL argument was empty.
pub const ZIP_STATUS_INVALID_URL: ZipStatus = 3;

/// The call panicked. The operation had no effect.
pub const ZIP_STATUS_PANIC: ZipStatus = 4;

/// Writes `status` when `out` is not null.
///
/// # Safety
///
/// `out` must be null or point to writable memory for the whole call.
pub(crate) unsafe fn write_status(out: *mut ZipStatus, status: ZipStatus) {
    if out.is_null() {
        return;
    }
    // SAFETY: the caller guarantees that `out` is writable.
    unsafe { *out = status };
}
