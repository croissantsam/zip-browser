//! A small HTML tree builder.
//!
//! It wraps the input in a document with `html`, `head` and `body`, and adds
//! elements and text where a browser would for a simple document. It is not
//! the HTML insertion-mode algorithm: see `AGENTS.md` for the known gaps.

use std::borrow::Cow;

use zip_dom::{Document, NodeId};

use crate::entities;
use crate::tokenizer::{Token, Tokenizer};

/// Elements that never take children and have no end tag.
const VOID_ELEMENTS: [&str; 14] = [
    "area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "param", "source",
    "track", "wbr",
];

/// Elements that belong in `head`.
const HEAD_ELEMENTS: [&str; 5] = ["base", "link", "meta", "style", "title"];

/// Parses `html` into a new document.
pub fn parse(html: &str) -> Document {
    TreeBuilder::new().build(html)
}

/// Builds a document from tokens.
pub struct TreeBuilder {
    document: Document,
    /// Open elements. The first entry is always the document root.
    stack: Vec<NodeId>,
    html: Option<NodeId>,
    head: Option<NodeId>,
    body: Option<NodeId>,
}

impl TreeBuilder {
    /// Creates a builder with an empty document.
    pub fn new() -> Self {
        let document = Document::new();
        let root = document.root();
        Self {
            document,
            stack: vec![root],
            html: None,
            head: None,
            body: None,
        }
    }

    /// Parses `html` and returns the document.
    pub fn build(mut self, html: &str) -> Document {
        let mut tokenizer = Tokenizer::new(html);
        while let Some(token) = tokenizer.next_token() {
            self.token(token);
        }
        self.document
    }

    fn token(&mut self, token: Token<'_>) {
        match token {
            Token::Doctype | Token::Comment => {}
            Token::Text(text) => self.text(text),
            Token::StartTag {
                name,
                attributes,
                self_closing,
            } => self.start_tag(&name, &attributes, self_closing),
            Token::EndTag { name } => self.end_tag(&name),
        }
    }

    fn text(&mut self, text: &str) {
        let decoded = entities::decode(text);
        if decoded.is_empty() {
            return;
        }
        let parent = self.current();
        // `parent` is a live node of this document, so this cannot fail.
        let _ = self.document.append_text(parent, &decoded);
    }

    fn start_tag(
        &mut self,
        name: &str,
        attributes: &[(Cow<'_, str>, Cow<'_, str>)],
        self_closing: bool,
    ) {
        match name {
            "html" => {
                let html = self.ensure_html();
                self.set_attributes(html, attributes);
                return;
            }
            "head" => {
                let head = self.ensure_head();
                self.set_attributes(head, attributes);
                return;
            }
            "body" => {
                let body = self.ensure_body();
                self.set_attributes(body, attributes);
                return;
            }
            _ => {}
        }

        let goes_in_head = self.body.is_none() && HEAD_ELEMENTS.contains(&name);
        let parent = if goes_in_head {
            self.ensure_head()
        } else if self.body.is_none() {
            self.ensure_body()
        } else {
            self.current()
        };

        let element = self.document.create_element(name);
        self.set_attributes(element, attributes);
        // `parent` is a live node of this document, so this cannot fail.
        let _ = self.document.append_child(parent, element);

        if !self_closing && !VOID_ELEMENTS.contains(&name) {
            self.stack.push(element);
        }
    }

    fn set_attributes(&mut self, id: NodeId, attributes: &[(Cow<'_, str>, Cow<'_, str>)]) {
        for (name, value) in attributes {
            let value = entities::decode(value);
            // `id` is an element of this document, so this cannot fail.
            let _ = self.document.set_attribute(id, name, &value);
        }
    }

    fn end_tag(&mut self, name: &str) {
        match name {
            "head" => {
                self.close_head();
                return;
            }
            // Browsers ignore these end tags, and so does this builder.
            "html" | "body" => return,
            _ => {}
        }

        let Some(position) = self
            .stack
            .iter()
            .rposition(|id| self.document.tag_name(*id) == Some(name))
        else {
            return;
        };
        if position > 0 {
            self.stack.truncate(position);
        }
    }

    /// Returns the element that receives new children.
    fn current(&mut self) -> NodeId {
        if self.body.is_none() && !self.in_head_content() {
            return self.ensure_body();
        }
        if self.stack.len() <= 1 {
            return self.ensure_body();
        }
        self.stack.last().copied().unwrap_or(self.document.root())
    }

    /// Returns `true` when the innermost open element holds raw head text.
    fn in_head_content(&self) -> bool {
        self.stack
            .last()
            .and_then(|id| self.document.tag_name(*id))
            .is_some_and(|name| matches!(name, "title" | "style" | "script"))
    }

    fn ensure_html(&mut self) -> NodeId {
        if let Some(html) = self.html {
            return html;
        }
        let root = self.document.document_node();
        let html = self.document.create_element("html");
        // The root node always exists, so this cannot fail.
        let _ = self.document.append_child(root, html);
        self.html = Some(html);
        self.stack = vec![root, html];
        html
    }

    fn ensure_head(&mut self) -> NodeId {
        let html = self.ensure_html();
        let head = match self.head {
            Some(head) => head,
            None => {
                let head = self.document.create_element("head");
                // `html` was just created, so this cannot fail.
                let _ = self.document.append_child(html, head);
                self.head = Some(head);
                head
            }
        };
        if !self.stack.contains(&head) {
            self.stack.push(head);
        }
        head
    }

    fn ensure_body(&mut self) -> NodeId {
        if let Some(body) = self.body {
            return body;
        }
        let html = self.ensure_html();
        if self.head.is_none() {
            let _ = self.ensure_head();
        }
        self.close_head();

        let body = self.document.create_element("body");
        // `html` was just created, so this cannot fail.
        let _ = self.document.append_child(html, body);
        self.body = Some(body);
        self.stack.push(body);
        body
    }

    fn close_head(&mut self) {
        let Some(head) = self.head else {
            return;
        };
        if let Some(position) = self.stack.iter().position(|id| *id == head) {
            self.stack.truncate(position);
        }
    }
}

impl Default for TreeBuilder {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tag_names(document: &Document) -> Vec<String> {
        let mut names = Vec::new();
        let mut stack = vec![document.root()];
        while let Some(id) = stack.pop() {
            if let Some(name) = document.tag_name(id) {
                names.push(name.to_owned());
            }
            let node = document.node(id).expect("node");
            for child in node.children().iter().rev() {
                stack.push(*child);
            }
        }
        names
    }

    #[test]
    fn wraps_input_in_html_head_and_body() {
        let document = parse("<!doctype html><p>hi</p>");
        let names = tag_names(&document);

        assert_eq!(names, ["html", "head", "body", "p"]);
        assert_eq!(document.title(), "");
    }

    #[test]
    fn reads_the_title() {
        let document = parse("<html><head><title>Zip &amp; Co</title></head><body></body></html>");

        assert_eq!(document.title(), "Zip & Co");
        assert_eq!(tag_names(&document), ["html", "head", "title", "body"]);
    }

    #[test]
    fn nests_elements_and_closes_them() {
        let document = parse("<div><p>one</p><p>two</p></div>");
        let body = document.find_first("body").expect("body");
        let div = document.find_first("div").expect("div");

        assert_eq!(document.text_content(body), "onetwo");
        assert_eq!(document.node(div).expect("div").children().len(), 2);
    }

    #[test]
    fn void_elements_take_no_children() {
        let document = parse("<p>a<br>b</p>");
        let paragraph = document.find_first("p").expect("p");

        assert_eq!(document.text_content(paragraph), "ab");
        assert_eq!(
            document
                .node(document.find_first("br").expect("br"))
                .expect("br")
                .children()
                .len(),
            0
        );
    }

    #[test]
    fn text_merges_into_one_node() {
        let document = parse("<p>a &amp; b</p>");
        let paragraph = document.find_first("p").expect("p");

        assert_eq!(document.text_content(paragraph), "a & b");
        assert_eq!(document.node(paragraph).expect("p").children().len(), 1);
    }

    #[test]
    fn attributes_are_decoded() {
        let document = parse(r#"<a href="?a=1&amp;b=2">x</a>"#);
        let anchor = document.find_first("a").expect("a");

        assert_eq!(document.attribute(anchor, "href"), Some("?a=1&b=2"));
    }

    #[test]
    fn body_starts_after_head_content() {
        let document = parse("<title>T</title><p>text</p>");
        let body = document.find_first("body").expect("body");

        assert_eq!(document.text_content(body), "text");
        assert_eq!(document.title(), "T");
    }

    #[test]
    fn stray_end_tags_are_ignored() {
        let document = parse("</div><p>ok</p></section>");

        assert_eq!(tag_names(&document), ["html", "head", "body", "p"]);
    }
}
