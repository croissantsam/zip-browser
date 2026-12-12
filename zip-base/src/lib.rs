//! Common primitives shared by every Zip crate.
//!
//! This crate holds types that must not depend on any other Zip crate:
//! generational handles and arenas, and interned strings.

mod arena;
mod atom;

pub use arena::{Arena, Id};
pub use atom::{Atom, AtomStore};
