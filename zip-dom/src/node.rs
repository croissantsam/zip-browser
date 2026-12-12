//! Nodes, their payload and their links.

use zip_base::{Atom, Id};

/// A handle to a node in a [`crate::Document`].
pub type NodeId = Id<Node>;

/// One node: a payload, its parent and its children.
pub struct Node {
    data: NodeData,
    parent: Option<NodeId>,
    children: Vec<NodeId>,
}

/// The payload of a node.
pub enum NodeData {
    /// The document root. It has no parent.
    Document,
    /// An element such as `html`, `head` or `p`.
    Element(Element),
    /// Character data.
    Text(String),
}

/// An element: an interned tag name and its attributes.
pub struct Element {
    name: Atom,
    attributes: Vec<Attribute>,
}

/// One attribute of an element.
pub struct Attribute {
    /// Interned, lowercased attribute name.
    pub name: Atom,
    /// Attribute value, with character references decoded.
    pub value: String,
}

impl Node {
    pub(crate) fn new(data: NodeData) -> Self {
        Self {
            data,
            parent: None,
            children: Vec::new(),
        }
    }

    pub(crate) fn set_parent(&mut self, parent: Option<NodeId>) {
        self.parent = parent;
    }

    pub(crate) fn children_mut(&mut self) -> &mut Vec<NodeId> {
        &mut self.children
    }

    pub(crate) fn element_mut(&mut self) -> Option<&mut Element> {
        match &mut self.data {
            NodeData::Element(element) => Some(element),
            _ => None,
        }
    }

    pub(crate) fn text_mut(&mut self) -> Option<&mut String> {
        match &mut self.data {
            NodeData::Text(text) => Some(text),
            _ => None,
        }
    }

    /// Returns the payload.
    pub fn data(&self) -> &NodeData {
        &self.data
    }

    /// Returns the parent, or `None` for the document root.
    pub fn parent(&self) -> Option<NodeId> {
        self.parent
    }

    /// Returns the children in document order.
    pub fn children(&self) -> &[NodeId] {
        &self.children
    }

    /// Returns the element, or `None` for text and document nodes.
    pub fn element(&self) -> Option<&Element> {
        match &self.data {
            NodeData::Element(element) => Some(element),
            _ => None,
        }
    }

    /// Returns the text, or `None` for other nodes.
    pub fn text(&self) -> Option<&str> {
        match &self.data {
            NodeData::Text(text) => Some(text),
            _ => None,
        }
    }
}

impl Element {
    pub(crate) fn new(name: Atom) -> Self {
        Self {
            name,
            attributes: Vec::new(),
        }
    }

    pub(crate) fn attributes_mut(&mut self) -> &mut Vec<Attribute> {
        &mut self.attributes
    }

    /// Returns the interned tag name.
    pub fn name(&self) -> Atom {
        self.name
    }

    /// Returns the attributes in source order.
    pub fn attributes(&self) -> &[Attribute] {
        &self.attributes
    }
}
