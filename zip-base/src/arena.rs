//! Generational arena storage.
//!
//! An [`Arena`] owns its values and hands out [`Id`] handles. A handle stays
//! valid until its value is removed. After removal the slot may be reused, and
//! the new handle has a different generation, so stale handles are detected
//! without reference counting.

use core::fmt;
use core::hash::{Hash, Hasher};
use core::marker::PhantomData;

/// A handle to a value stored in an [`Arena`].
///
/// The handle is 8 bytes: a slot index and a generation counter. It is
/// `Copy`, so it can be stored in DOM nodes, style maps and layout trees
/// without allocation.
pub struct Id<T> {
    index: u32,
    generation: u32,
    marker: PhantomData<fn() -> T>,
}

impl<T> Id<T> {
    /// Returns the slot index. Useful only together with the owning arena.
    pub const fn index(self) -> u32 {
        self.index
    }

    /// Returns the generation of the slot.
    pub const fn generation(self) -> u32 {
        self.generation
    }
}

impl<T> Clone for Id<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> Copy for Id<T> {}

impl<T> PartialEq for Id<T> {
    fn eq(&self, other: &Self) -> bool {
        self.index == other.index && self.generation == other.generation
    }
}

impl<T> Eq for Id<T> {}

impl<T> Hash for Id<T> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.index.hash(state);
        self.generation.hash(state);
    }
}

impl<T> fmt::Debug for Id<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Id")
            .field("index", &self.index)
            .field("generation", &self.generation)
            .finish()
    }
}

struct Slot<T> {
    generation: u32,
    value: Option<T>,
}

/// Dense storage for values addressed by [`Id`].
///
/// The arena keeps a free list of removed slots, so repeated insertions do not
/// grow the slot buffer. Values are stored inline in a `Vec` with no
/// per-value allocation.
pub struct Arena<T> {
    slots: Vec<Slot<T>>,
    free: Vec<u32>,
    len: usize,
}

impl<T> Arena<T> {
    /// Creates an empty arena.
    pub const fn new() -> Self {
        Self {
            slots: Vec::new(),
            free: Vec::new(),
            len: 0,
        }
    }

    /// Inserts a value and returns its handle.
    pub fn insert(&mut self, value: T) -> Id<T> {
        if let Some(index) = self.free.pop() {
            let slot = &mut self.slots[index as usize];
            debug_assert!(slot.value.is_none());
            slot.value = Some(value);
            self.len += 1;
            return Id {
                index,
                generation: slot.generation,
                marker: PhantomData,
            };
        }

        assert!(
            self.slots.len() < u32::MAX as usize,
            "arena capacity exceeded"
        );
        let index = self.slots.len() as u32;
        self.slots.push(Slot {
            generation: 0,
            value: Some(value),
        });
        self.len += 1;
        Id {
            index,
            generation: 0,
            marker: PhantomData,
        }
    }

    /// Removes the value behind `id` and returns it.
    ///
    /// Returns `None` for an unknown, stale or already removed handle.
    pub fn remove(&mut self, id: Id<T>) -> Option<T> {
        let slot = self.slots.get_mut(id.index as usize)?;
        if slot.generation != id.generation {
            return None;
        }
        let value = slot.value.take()?;
        slot.generation = slot.generation.wrapping_add(1);
        self.free.push(id.index);
        self.len -= 1;
        Some(value)
    }

    /// Returns a reference to the value behind `id`.
    pub fn get(&self, id: Id<T>) -> Option<&T> {
        let slot = self.slots.get(id.index as usize)?;
        if slot.generation != id.generation {
            return None;
        }
        slot.value.as_ref()
    }

    /// Returns a mutable reference to the value behind `id`.
    pub fn get_mut(&mut self, id: Id<T>) -> Option<&mut T> {
        let slot = self.slots.get_mut(id.index as usize)?;
        if slot.generation != id.generation {
            return None;
        }
        slot.value.as_mut()
    }

    /// Returns the number of live values.
    pub fn len(&self) -> usize {
        self.len
    }

    /// Returns `true` when the arena holds no values.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
}

impl<T> Default for Arena<T> {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn insert_and_get() {
        let mut arena = Arena::new();
        let a = arena.insert("a");
        let b = arena.insert("b");

        assert_eq!(arena.get(a), Some(&"a"));
        assert_eq!(arena.get(b), Some(&"b"));
        assert_eq!(arena.len(), 2);
    }

    #[test]
    fn remove_returns_the_value() {
        let mut arena = Arena::new();
        let a = arena.insert(7);

        assert_eq!(arena.remove(a), Some(7));
        assert_eq!(arena.remove(a), None);
        assert_eq!(arena.get(a), None);
        assert!(arena.is_empty());
    }

    #[test]
    fn reused_slot_gets_a_new_generation() {
        let mut arena = Arena::new();
        let stale = arena.insert(1);
        assert_eq!(arena.remove(stale), Some(1));

        let fresh = arena.insert(2);
        assert_eq!(fresh.index(), stale.index());
        assert_ne!(fresh.generation(), stale.generation());
        assert_eq!(arena.get(stale), None);
        assert_eq!(arena.get(fresh), Some(&2));
    }

    #[test]
    fn slot_buffer_is_reused() {
        let mut arena = Arena::new();
        let ids: Vec<_> = (0..8).map(|value| arena.insert(value)).collect();
        for id in &ids {
            arena.remove(*id);
        }
        let slot_count = arena.slots.len();

        for value in 0..8 {
            arena.insert(value);
        }

        assert_eq!(arena.slots.len(), slot_count);
        assert_eq!(arena.len(), 8);
    }
}
