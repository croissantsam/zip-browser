//! Explicit bindings from JavaScript globals to Rust data.
//!
//! Each module installs its own object. Bindings receive raw pointers to
//! runtime-owned storage; the runtime keeps that storage alive for the whole
//! isolate lifetime.

pub(crate) mod console;
pub(crate) mod document;
