//! The document and the arena that owns its nodes.

use zip_base::{Arena, AtomStore};

use crate::node::{Attribute, Element, Node, NodeData, NodeId};

/// A document tree.
///
/// All nodes live in one arena, so a node reference costs one [`NodeId`] and a
/// lookup. The document owns its interned tag names and is dropped with the
/// page that owns it.
pub struct Document {
    nodes: Arena<Node>,
    atoms: AtomStore,
    root: NodeId,
}

impl Document {
    /// Creates a document with only its root node.
    pub fn new() -> Self {
        let mut nodes = Arena::new();
        let root = nodes.insert(Node::new(NodeData::Document));
        Self {
            nodes,
            atoms: AtomStore::new(),
            root,
        }
    }

    /// Returns the document root.
    pub fn root(&self) -> NodeId {
        self.root
    }

    /// Returns the number of nodes.
    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    /// Returns `true` when the document has no nodes besides its root.
    pub fn is_empty(&self) -> bool {
        self.nodes.len() <= 1
    }

    /// Returns the node behind `id`.
    pub fn node(&self, id: NodeId) -> Option<&Node> {
        self.nodes.get(id)
    }

    /// Creates a detached element.
    ///
    /// The tag name is interned and lowercased by the caller.
    pub fn create_element(&mut self, name: &str) -> NodeId {
        let name = self.atoms.intern(name);
        self.nodes
            .insert(Node::new(NodeData::Element(Element::new(name))))
    }

    /// Creates a detached text node.
    pub fn create_text(&mut self, text: &str) -> NodeId {
        self.nodes
            .insert(Node::new(NodeData::Text(text.to_owned())))
    }

    /// Appends `child` as the last child of `parent`.
    pub fn append_child(&mut self, parent: NodeId, child: NodeId) {
        if let Some(node) = self.nodes.get_mut(child) {
            node.set_parent(Some(parent));
        }
        if let Some(node) = self.nodes.get_mut(parent) {
            node.children_mut().push(child);
        }
    }

    /// Appends text to `parent`, merging it with a trailing text node.
    pub fn append_text(&mut self, parent: NodeId, text: &str) {
        let last = self
            .nodes
            .get(parent)
            .and_then(|node| node.children().last().copied());
        if let Some(last) = last {
            if let Some(existing) = self.nodes.get_mut(last).and_then(Node::text_mut) {
                existing.push_str(text);
                return;
            }
        }
        let child = self.create_text(text);
        self.append_child(parent, child);
    }

    /// Adds an attribute to an element, replacing an attribute of that name.
    pub fn set_attribute(&mut self, id: NodeId, name: &str, value: &str) {
        let name = self.atoms.intern(name);
        let Some(element) = self.nodes.get_mut(id).and_then(Node::element_mut) else {
            return;
        };
        for attribute in element.attributes_mut() {
            if attribute.name == name {
                attribute.value.clear();
                attribute.value.push_str(value);
                return;
            }
        }
        element.attributes_mut().push(Attribute {
            name,
            value: value.to_owned(),
        });
    }

    /// Returns the tag name of `id`, or `None` for text and document nodes.
    pub fn tag_name(&self, id: NodeId) -> Option<&str> {
        let atom = self.nodes.get(id)?.element()?.name();
        Some(self.atoms.resolve(atom))
    }

    /// Returns the value of the attribute `name` on element `id`.
    pub fn attribute(&self, id: NodeId, name: &str) -> Option<&str> {
        let element = self.nodes.get(id)?.element()?;
        element
            .attributes()
            .iter()
            .find(|attribute| self.atoms.resolve(attribute.name) == name)
            .map(|attribute| attribute.value.as_str())
    }

    /// Returns the first element whose `id` attribute is `id`.
    ///
    /// An empty `id` matches nothing, which follows the DOM lookup rules.
    pub fn get_element_by_id(&self, id: &str) -> Option<NodeId> {
        if id.is_empty() {
            return None;
        }
        let mut stack = vec![self.root];
        while let Some(node_id) = stack.pop() {
            let Some(node) = self.nodes.get(node_id) else {
                continue;
            };
            if node.element().is_some() && self.attribute(node_id, "id") == Some(id) {
                return Some(node_id);
            }
            for child in node.children().iter().rev() {
                stack.push(*child);
            }
        }
        None
    }

    /// Returns the text of `id` and its descendants, in document order.
    pub fn text_content(&self, id: NodeId) -> String {
        let mut out = String::new();
        let mut stack = vec![id];
        while let Some(node_id) = stack.pop() {
            let Some(node) = self.nodes.get(node_id) else {
                continue;
            };
            if let Some(text) = node.text() {
                out.push_str(text);
                continue;
            }
            for child in node.children().iter().rev() {
                stack.push(*child);
            }
        }
        out
    }

    /// Returns the first element with tag `tag`, in document order.
    pub fn find_first(&self, tag: &str) -> Option<NodeId> {
        let mut stack = vec![self.root];
        while let Some(id) = stack.pop() {
            let Some(node) = self.nodes.get(id) else {
                continue;
            };
            if node.element().is_some() && self.tag_name(id) == Some(tag) {
                return Some(id);
            }
            for child in node.children().iter().rev() {
                stack.push(*child);
            }
        }
        None
    }

    /// Returns the text of the first `title` element, trimmed.
    pub fn title(&self) -> String {
        let Some(title) = self.find_first("title") else {
            return String::new();
        };
        self.text_content(title).trim().to_owned()
    }
}

impl Default for Document {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_document_has_only_a_root() {
        let document = Document::new();

        assert!(document.is_empty());
        assert_eq!(document.len(), 1);
        assert!(document.node(document.root()).is_some());
    }

    #[test]
    fn appends_elements_and_text() {
        let mut document = Document::new();
        let root = document.root();
        let body = document.create_element("body");
        document.append_child(root, body);
        let text = document.create_text("hello");
        document.append_child(body, text);

        let node = document.node(body).expect("body");
        assert_eq!(node.children().len(), 1);
        assert_eq!(document.node(text).expect("text").parent(), Some(body));
        assert_eq!(document.text_content(root), "hello");
    }

    #[test]
    fn trailing_text_is_merged() {
        let mut document = Document::new();
        let root = document.root();
        document.append_text(root, "a");
        document.append_text(root, "b");

        assert_eq!(document.len(), 2);
        assert_eq!(document.text_content(root), "ab");
    }

    #[test]
    fn attributes_are_interned_and_replaced() {
        let mut document = Document::new();
        let root = document.root();
        let div = document.create_element("div");
        document.append_child(root, div);
        document.set_attribute(div, "class", "one");
        document.set_attribute(div, "id", "main");
        document.set_attribute(div, "class", "two");

        assert_eq!(document.attribute(div, "class"), Some("two"));
        assert_eq!(document.attribute(div, "id"), Some("main"));
        assert_eq!(document.attribute(div, "missing"), None);
        let element = document.node(div).and_then(Node::element).expect("div");
        assert_eq!(element.attributes().len(), 2);
    }

    #[test]
    fn finds_elements_and_reads_the_title() {
        let mut document = Document::new();
        let root = document.root();
        let head = document.create_element("head");
        let title = document.create_element("title");
        document.append_child(root, head);
        document.append_child(head, title);
        document.append_text(title, "  Zip  ");

        assert_eq!(document.find_first("head"), Some(head));
        assert_eq!(document.find_first("title"), Some(title));
        assert_eq!(document.find_first("body"), None);
        assert_eq!(document.title(), "Zip");
    }

    #[test]
    fn finds_elements_by_id_in_tree_order() {
        let mut document = Document::new();
        let root = document.root();
        let outer = document.create_element("div");
        let inner = document.create_element("p");
        document.append_child(root, outer);
        document.append_child(outer, inner);
        document.set_attribute(outer, "id", "main");
        document.set_attribute(inner, "id", "main");

        assert_eq!(document.get_element_by_id("main"), Some(outer));
        assert_eq!(document.get_element_by_id("missing"), None);
        assert_eq!(document.get_element_by_id(""), None);
    }

    #[test]
    fn text_content_walks_nested_nodes() {
        let mut document = Document::new();
        let root = document.root();
        let outer = document.create_element("div");
        let inner = document.create_element("p");
        document.append_child(root, outer);
        document.append_child(outer, inner);
        document.append_text(inner, "in");
        let tail = document.create_text("out");
        document.append_child(outer, tail);

        assert_eq!(document.text_content(outer), "inout");
    }
}
