//! Engine, page and frame lifecycle.
//!
//! The engine owns policy that outlives a page. A [`Page`] owns everything
//! tied to one document and releases it when the page closes.

mod history;
mod page;

pub use page::Page;

/// The browser engine.
///
/// For now the engine holds no shared state. Networking, caches and the
/// rendering backend attach to it in later milestones.
#[derive(Debug, Default)]
pub struct Engine;

impl Engine {
    /// Creates an engine.
    pub fn new() -> Self {
        Self
    }

    /// Opens a new page showing the empty document at `about:blank`.
    pub fn open_page(&self) -> Page {
        Page::new()
    }

    /// Opens a new page whose session history starts at `url`.
    ///
    /// An empty `url` means `about:blank`.
    pub fn open_page_at(&self, url: &str) -> Page {
        Page::at(url)
    }
}
