//! Interned strings.
//!
//! Tokenizers, parsers and selectors see the same short strings many times.
//! [`AtomStore`] stores each distinct string once and returns a 4-byte
//! [`Atom`] that can be copied and hashed cheaply.
//!
//! The store is owned by one document and dropped with it. It is not a cache:
//! it has no eviction because its lifetime is bounded by the document.

use core::fmt;
use std::collections::HashMap;

/// A 4-byte handle to a string held by an [`AtomStore`].
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Atom(u32);

impl Atom {
    /// Returns the index of the string in its store.
    pub const fn index(self) -> u32 {
        self.0
    }
}

impl fmt::Debug for Atom {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Atom({})", self.0)
    }
}

/// Owns interned strings and maps them to [`Atom`] handles.
pub struct AtomStore {
    strings: Vec<Box<str>>,
    lookup: HashMap<Box<str>, u32>,
}

impl AtomStore {
    /// Creates an empty store.
    pub fn new() -> Self {
        Self {
            strings: Vec::new(),
            lookup: HashMap::new(),
        }
    }

    /// Returns the atom for `text`, adding it to the store when new.
    pub fn intern(&mut self, text: &str) -> Atom {
        if let Some(&index) = self.lookup.get(text) {
            return Atom(index);
        }

        assert!(
            self.strings.len() < u32::MAX as usize,
            "intern table capacity exceeded"
        );
        let index = self.strings.len() as u32;
        let owned: Box<str> = Box::from(text);
        self.lookup.insert(owned.clone(), index);
        self.strings.push(owned);
        Atom(index)
    }

    /// Returns the string for `atom`.
    ///
    /// # Panics
    ///
    /// Panics when `atom` came from a different store.
    pub fn resolve(&self, atom: Atom) -> &str {
        &self.strings[atom.0 as usize]
    }

    /// Returns the number of interned strings.
    pub fn len(&self) -> usize {
        self.strings.len()
    }

    /// Returns `true` when no string is interned.
    pub fn is_empty(&self) -> bool {
        self.strings.is_empty()
    }
}

impl Default for AtomStore {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn equal_strings_share_one_atom() {
        let mut store = AtomStore::new();
        let first = store.intern("div");
        let second = store.intern("div");

        assert_eq!(first, second);
        assert_eq!(store.len(), 1);
        assert_eq!(store.resolve(first), "div");
    }

    #[test]
    fn distinct_strings_get_distinct_atoms() {
        let mut store = AtomStore::new();
        let div = store.intern("div");
        let span = store.intern("span");

        assert_ne!(div, span);
        assert_eq!(store.resolve(div), "div");
        assert_eq!(store.resolve(span), "span");
    }

    #[test]
    fn empty_string_is_interned_once() {
        let mut store = AtomStore::new();
        let a = store.intern("");
        let b = store.intern("");

        assert_eq!(a, b);
        assert_eq!(store.resolve(a), "");
        assert!(!store.is_empty());
    }

    #[test]
    fn many_strings_stay_resolvable() {
        let mut store = AtomStore::new();
        let atoms: Vec<_> = (0..512)
            .map(|i| store.intern(&format!("tag-{i}")))
            .collect();

        for (i, atom) in atoms.iter().enumerate() {
            assert_eq!(store.resolve(*atom), format!("tag-{i}"));
        }
        assert_eq!(store.len(), 512);
    }
}
