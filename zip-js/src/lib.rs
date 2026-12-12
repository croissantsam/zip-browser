//! JavaScript runtime backed by V8.
//!
//! This crate isolates V8 from the rest of Zip. The engine and its page own
//! one [`JsRuntime`] per page; nothing else links against V8.
//!
//! # Public interface
//!
//! [`JsRuntime::evaluate`] compiles and runs one classic script. The result is
//! a small [`JsValue`], so no V8 handle escapes this crate. A script error is
//! a [`JsError`] with a message and, when V8 reports one, a line number.
//!
//! # Bindings
//!
//! Bindings are explicit Rust functions, not implicit conversions. The
//! runtime exposes `console.log`, `console.warn`, `console.error` and a
//! read-only `document` object with `title` and `getElementById`. The
//! `getElementById` result is a snapshot (`id`, `tagName`, `textContent`), not
//! a live DOM node; DOM mutation bindings arrive later.
//!
//! # Limits
//!
//! One V8 isolate per page. The engine creates it on the first script, so a
//! page without JavaScript pays no V8 memory. Scripts run synchronously.

mod bindings;
mod console;
mod runtime;
mod value;

pub use runtime::JsRuntime;
pub use value::{JsError, JsValue};
