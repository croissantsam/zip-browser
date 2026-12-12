//! One page and its document state.

use zip_dom::Document;
use zip_js::{JsError, JsRuntime, JsValue};

use crate::history::History;

/// The document a page shows before it loads anything.
const EMPTY_DOCUMENT: &str = "<html><head></head><body></body></html>";

/// A single browsing context.
///
/// A page owns the document, its session history and its one JavaScript
/// runtime. Navigation resets that state; closing the page drops it.
///
/// # Current limits
///
/// Document loading is not implemented yet (milestone M4). Navigation records
/// the URL, resets the document to the empty page, and adds a history entry.
/// A new document also gets a new JavaScript realm.
pub struct Page {
    url: String,
    title: String,
    source: String,
    history: History,
    document: Document,
    js: Option<JsRuntime>,
}

impl Page {
    /// Creates a page that shows the empty document at `about:blank`.
    pub fn new() -> Self {
        Self::at("about:blank")
    }

    /// Creates a page whose session history starts at `url`.
    ///
    /// An empty `url` means `about:blank`. The initial page has no back or
    /// forward entry, which matches a freshly opened tab.
    pub fn at(url: &str) -> Self {
        let url = if url.is_empty() { "about:blank" } else { url };
        let document = zip_html::parse(EMPTY_DOCUMENT);
        let title = document.title();

        Self {
            url: String::from(url),
            title,
            source: String::from(EMPTY_DOCUMENT),
            history: History::new(url),
            document,
            js: None,
        }
    }

    /// Replaces the document with `source` and parses it.
    ///
    /// The URL and history do not change: loading a document is not a
    /// navigation. The title comes from the first `title` element, and the old
    /// JavaScript realm is dropped with the old document.
    pub fn load_html(&mut self, source: &str) {
        let document = zip_html::parse(source);
        self.title = document.title();
        self.source.clear();
        self.source.push_str(source);
        self.document = document;
        self.js = None;
    }

    /// Runs a classic script in the page and returns its result.
    ///
    /// The runtime is created on the first call, so a page without scripts
    /// pays no V8 memory.
    pub fn execute_script(&mut self, source: &str) -> Result<JsValue, JsError> {
        let runtime = self.js.get_or_insert_with(JsRuntime::new);
        runtime.evaluate(&self.document, source)
    }

    /// Returns the current document.
    pub fn document(&self) -> &Document {
        &self.document
    }

    /// Returns the current document URL.
    pub fn url(&self) -> &str {
        &self.url
    }

    /// Returns the current document title.
    pub fn title(&self) -> &str {
        &self.title
    }

    /// Returns the current page source.
    pub fn source(&self) -> &str {
        &self.source
    }

    /// Returns `true` when an older history entry exists.
    pub fn can_go_back(&self) -> bool {
        self.history.can_go_back()
    }

    /// Returns `true` when a newer history entry exists.
    pub fn can_go_forward(&self) -> bool {
        self.history.can_go_forward()
    }

    /// Navigates to `url` and resets the document.
    ///
    /// `url` becomes the current history entry and newer entries are dropped.
    pub fn navigate(&mut self, url: &str) {
        self.history.push(url);
        self.show(url);
    }

    /// Moves to the previous history entry.
    ///
    /// Returns `false` and changes nothing when there is no older entry.
    pub fn go_back(&mut self) -> bool {
        let Some(url) = self.history.back() else {
            return false;
        };
        let url = url.to_owned();
        self.show(&url);
        true
    }

    /// Moves to the next history entry.
    ///
    /// Returns `false` and changes nothing when there is no newer entry.
    pub fn go_forward(&mut self) -> bool {
        let Some(url) = self.history.forward() else {
            return false;
        };
        let url = url.to_owned();
        self.show(&url);
        true
    }

    /// Re-parses the current source.
    ///
    /// There is no network resource yet (milestone M4), so reload re-parses
    /// the source the page already holds.
    pub fn reload(&mut self) {
        let source = std::mem::take(&mut self.source);
        self.load_html(&source);
    }

    fn show(&mut self, url: &str) {
        self.url.clear();
        self.url.push_str(url);
        self.reset_document();
    }

    fn reset_document(&mut self) {
        self.document = zip_html::parse(EMPTY_DOCUMENT);
        self.title.clear();
        self.title.push_str(&self.document.title());
        self.source.clear();
        self.source.push_str(EMPTY_DOCUMENT);
        self.js = None;
    }
}

impl Default for Page {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_page_is_blank() {
        let page = Page::new();

        assert_eq!(page.url(), "about:blank");
        assert_eq!(page.title(), "");
        assert_eq!(page.source(), EMPTY_DOCUMENT);
        assert!(!page.can_go_back());
        assert!(!page.can_go_forward());
    }

    #[test]
    fn navigate_records_the_url() {
        let mut page = Page::new();
        page.navigate("https://example.com/");

        assert_eq!(page.url(), "https://example.com/");
        assert_eq!(page.title(), "");
        assert_eq!(page.source(), EMPTY_DOCUMENT);
        assert!(page.can_go_back());
        assert!(!page.can_go_forward());
    }

    #[test]
    fn back_and_forward_walk_the_history() {
        let mut page = Page::new();
        page.navigate("https://example.com/one");
        page.navigate("https://example.com/two");

        assert!(page.go_back());
        assert_eq!(page.url(), "https://example.com/one");
        assert!(page.go_back());
        assert_eq!(page.url(), "about:blank");
        assert!(!page.go_back());
        assert_eq!(page.url(), "about:blank");

        assert!(page.go_forward());
        assert_eq!(page.url(), "https://example.com/one");
        assert!(page.go_forward());
        assert_eq!(page.url(), "https://example.com/two");
        assert!(!page.go_forward());
    }

    #[test]
    fn navigating_after_back_drops_forward_entries() {
        let mut page = Page::new();
        page.navigate("https://example.com/one");
        page.navigate("https://example.com/two");
        page.go_back();
        page.navigate("https://example.com/three");

        assert_eq!(page.url(), "https://example.com/three");
        assert!(!page.can_go_forward());
        assert!(page.go_back());
        assert_eq!(page.url(), "https://example.com/one");
    }

    #[test]
    fn a_page_can_start_at_a_url() {
        let mut page = Page::at("https://example.com/start");

        assert_eq!(page.url(), "https://example.com/start");
        assert!(!page.can_go_back());
        assert!(!page.go_forward());

        page.reload();
        assert_eq!(page.url(), "https://example.com/start");
    }

    #[test]
    fn empty_url_means_about_blank() {
        let page = Page::at("");

        assert_eq!(page.url(), "about:blank");
    }

    #[test]
    fn reload_keeps_url_and_history() {
        let mut page = Page::new();
        page.navigate("https://example.com/");

        page.reload();

        assert_eq!(page.url(), "https://example.com/");
        assert_eq!(page.source(), EMPTY_DOCUMENT);
        assert!(page.can_go_back());
    }

    #[test]
    fn load_sets_the_title_and_document() {
        let mut page = Page::new();
        page.load_html("<title>Home</title><p id=x>Hello</p>");

        assert_eq!(page.title(), "Home");
        assert!(page.document().get_element_by_id("x").is_some());
    }

    #[test]
    fn scripts_see_the_loaded_document() {
        let mut page = Page::new();
        page.load_html("<p id=greeting>Hello</p>");

        let value = page
            .execute_script("document.getElementById('greeting').textContent")
            .expect("script runs");

        assert_eq!(value, JsValue::String(String::from("Hello")));
    }

    #[test]
    fn a_new_document_drops_the_script_realm() {
        let mut page = Page::new();
        page.execute_script("var kept = 1;").expect("script runs");

        page.navigate("https://example.com/");
        let value = page.execute_script("typeof kept").expect("script runs");

        assert_eq!(value, JsValue::String(String::from("undefined")));
    }

    #[test]
    fn script_errors_are_reported() {
        let mut page = Page::new();

        let error = page
            .execute_script("throw new Error('boom')")
            .expect_err("script must fail");

        assert!(error.message().contains("boom"));
    }
}
