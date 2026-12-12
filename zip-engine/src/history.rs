//! Session history of one page.
//!
//! History is bounded: a page keeps at most [`MAX_ENTRIES`] URLs and drops the
//! oldest entry when a new one arrives. Without a limit, a long session would
//! grow without bound.

/// Maximum number of entries kept per page.
pub(crate) const MAX_ENTRIES: usize = 64;

/// The visited URLs of one page and the position of the current one.
///
/// # Invariants
///
/// - `entries` is never empty.
/// - `index` is always a valid index into `entries`.
pub(crate) struct History {
    entries: Vec<String>,
    index: usize,
}

impl History {
    /// Creates history with one entry: the page it starts on.
    pub(crate) fn new(entry: &str) -> Self {
        Self {
            entries: vec![entry.to_owned()],
            index: 0,
        }
    }

    /// Records `url` as the current entry.
    ///
    /// Entries after the current position are discarded, because they are no
    /// longer reachable with the forward button.
    pub(crate) fn push(&mut self, url: &str) {
        self.entries.truncate(self.index + 1);
        self.entries.push(url.to_owned());

        if self.entries.len() > MAX_ENTRIES {
            self.entries.remove(0);
        }
        self.index = self.entries.len() - 1;
    }

    /// Moves to the previous entry and returns it.
    pub(crate) fn back(&mut self) -> Option<&str> {
        if self.index == 0 {
            return None;
        }
        self.index -= 1;
        Some(&self.entries[self.index])
    }

    /// Moves to the next entry and returns it.
    pub(crate) fn forward(&mut self) -> Option<&str> {
        if self.index + 1 >= self.entries.len() {
            return None;
        }
        self.index += 1;
        Some(&self.entries[self.index])
    }

    /// Returns `true` when an older entry exists.
    pub(crate) fn can_go_back(&self) -> bool {
        self.index > 0
    }

    /// Returns `true` when a newer entry exists.
    pub(crate) fn can_go_forward(&self) -> bool {
        self.index + 1 < self.entries.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn current(history: &History) -> &str {
        &history.entries[history.index]
    }

    #[test]
    fn starts_with_one_entry() {
        let history = History::new("about:blank");

        assert_eq!(current(&history), "about:blank");
        assert!(!history.can_go_back());
        assert!(!history.can_go_forward());
    }

    #[test]
    fn walks_back_and_forward() {
        let mut history = History::new("about:blank");
        history.push("https://example.com/");
        history.push("https://example.com/two");

        assert_eq!(history.back(), Some("https://example.com/"));
        assert_eq!(history.back(), Some("about:blank"));
        assert_eq!(history.back(), None);
        assert!(history.can_go_forward());

        assert_eq!(history.forward(), Some("https://example.com/"));
        assert_eq!(history.forward(), Some("https://example.com/two"));
        assert_eq!(history.forward(), None);
    }

    #[test]
    fn new_entry_drops_forward_history() {
        let mut history = History::new("about:blank");
        history.push("https://example.com/");
        history.back();
        history.push("https://other.example/");

        assert!(!history.can_go_forward());
        assert_eq!(current(&history), "https://other.example/");
        assert_eq!(history.back(), Some("about:blank"));
    }

    #[test]
    fn oldest_entry_is_dropped_at_the_limit() {
        let mut history = History::new("about:blank");
        for index in 1..=MAX_ENTRIES * 2 {
            history.push(&format!("https://example.com/{index}"));
        }

        assert_eq!(history.entries.len(), MAX_ENTRIES);
        assert_eq!(
            current(&history),
            format!("https://example.com/{}", MAX_ENTRIES * 2)
        );

        let mut steps = 0;
        while history.back().is_some() {
            steps += 1;
        }
        assert_eq!(steps, MAX_ENTRIES - 1);
    }
}
