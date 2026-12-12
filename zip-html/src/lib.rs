//! HTML tokenizer and tree builder.
//!
//! [`parse`] turns an HTML string into a [`zip_dom::Document`]. The tokenizer
//! reads tags, attributes, text, comments and doctypes; the tree builder
//! attaches them to a document with `html`, `head` and `body` elements.
//!
//! # Current limits
//!
//! This is a small subset of the HTML parsing algorithm. See `AGENTS.md` for
//! the list of known gaps before relying on it.

mod entities;
mod tokenizer;
mod tree_builder;

pub use tokenizer::{Token, Tokenizer};
pub use tree_builder::{TreeBuilder, parse};
