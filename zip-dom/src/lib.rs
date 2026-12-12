//! The document tree.
//!
//! Nodes live in one [`zip_base::Arena`] and are addressed by [`NodeId`]. The
//! DOM is the source of truth: style, layout and script state refer to these
//! nodes and never keep a second copy of the tree.

mod document;
mod error;
mod node;

pub use document::Document;
pub use error::DomError;
pub use node::{Attribute, Element, Node, NodeData, NodeId};
