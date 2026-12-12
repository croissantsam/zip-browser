//! Errors returned by DOM mutations.

use core::fmt;

/// Why a DOM mutation was rejected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DomError {
    /// The handle does not belong to this document, or it was removed.
    UnknownNode,
    /// The node exists but is not an element, so it takes no attributes.
    NotAnElement,
    /// The operation would make a node its own child.
    SelfAppend,
}

impl fmt::Display for DomError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let message = match self {
            Self::UnknownNode => "node is not part of this document",
            Self::NotAnElement => "node is not an element",
            Self::SelfAppend => "a node cannot be its own child",
        };
        formatter.write_str(message)
    }
}

impl std::error::Error for DomError {}
