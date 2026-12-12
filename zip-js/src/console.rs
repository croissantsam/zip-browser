//! Bounded console output for diagnostics.
//!
//! The buffer keeps the most recent lines. It is not a cache for rendering;
//! it exists so the engine can report script output without growing without
//! limit.

use std::collections::VecDeque;

/// Maximum number of retained console lines.
const MAX_LINES: usize = 64;

/// Recent lines written by the page's scripts.
pub(crate) struct ConsoleLines {
    lines: VecDeque<String>,
}

impl ConsoleLines {
    pub(crate) fn new() -> Self {
        Self {
            lines: VecDeque::with_capacity(MAX_LINES),
        }
    }

    /// Appends a line, removing the oldest line when the buffer is full.
    pub(crate) fn push(&mut self, line: String) {
        if self.lines.len() == MAX_LINES {
            self.lines.pop_front();
        }
        self.lines.push_back(line);
    }

    /// Iterates over the retained lines, oldest first.
    pub(crate) fn lines(&self) -> impl Iterator<Item = &str> {
        self.lines.iter().map(String::as_str)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_only_the_newest_lines() {
        let mut lines = ConsoleLines::new();
        for index in 0..MAX_LINES + 4 {
            lines.push(format!("line {index}"));
        }

        let kept: Vec<&str> = lines.lines().collect();
        assert_eq!(kept.len(), MAX_LINES);
        assert_eq!(kept.first(), Some(&"line 4"));
        assert_eq!(kept.last(), Some(&"line 67"));
    }
}
