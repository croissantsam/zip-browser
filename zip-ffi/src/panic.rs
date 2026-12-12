//! Panic barrier for the C ABI.
//!
//! Unwinding across an `extern "C"` frame is undefined behavior. Every entry
//! point runs its body inside [`guard`], so a panic becomes a status code.
//!
//! `AssertUnwindSafe` is sound here: a body only touches handles the shell
//! passes in, and on a panic the caller sees an error and keeps ownership of
//! nothing new, so no broken invariant is observed afterwards.

use std::panic::{AssertUnwindSafe, catch_unwind};

/// Runs `body` and returns `None` when it panics.
pub(crate) fn guard<T>(body: impl FnOnce() -> T) -> Option<T> {
    catch_unwind(AssertUnwindSafe(body)).ok()
}
