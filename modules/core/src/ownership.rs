//! Explicit value movement and lifetime operations.

use crate::{Tag, Value, ValueError};

impl Value {
    /// Transfers the value and invalidates the source slot.
    pub fn move_value(&mut self) -> Result<Self, ValueError> {
        if !self.is_valid() {
            return Err(ValueError::Invalid);
        }
        let moved = Self::with_payload(self.tag(), self.raw_payload());
        self.invalidate_in_place();
        Ok(moved)
    }

    /// Acquires another logical owner without touching a real heap yet.
    pub fn retain(&self) -> Result<Self, ValueError> {
        self.is_valid()
            .then(|| Self::with_payload(self.tag(), self.raw_payload()))
            .ok_or(ValueError::Invalid)
    }

    /// Releases this slot.
    pub fn release(&mut self) {
        self.invalidate_in_place();
    }

    /// Borrows a valid value without acquiring ownership.
    pub fn borrow(&self) -> Result<&Self, ValueError> {
        self.is_valid().then_some(self).ok_or(ValueError::Invalid)
    }

    /// Replaces the slot and returns its previous value.
    pub fn replace(&mut self, replacement: Self) -> Result<Self, ValueError> {
        if !replacement.is_valid() {
            return Err(ValueError::Invalid);
        }
        Ok(core::mem::replace(self, replacement))
    }

    /// Checks whether heap storage can be made unique.
    pub fn ensure_unique(&mut self) -> Result<(), ValueError> {
        match self.tag() {
            Tag::Heap => Err(ValueError::Unsupported("ensure_unique")),
            Tag::Invalid => Err(ValueError::Invalid),
            _ => Ok(()),
        }
    }

    /// Separates shared heap storage when the heap policy supports it.
    pub fn separate(&self) -> Result<Self, ValueError> {
        match self.tag() {
            Tag::Heap => Err(ValueError::Unsupported("separate")),
            Tag::Invalid => Err(ValueError::Invalid),
            _ => self.retain(),
        }
    }

    /// Materializes a value that is currently virtual.
    pub fn materialize(&mut self) -> Result<(), ValueError> {
        self.is_valid().then_some(()).ok_or(ValueError::Invalid)
    }

    /// Promotes a temporary value to a longer-lived region.
    pub fn promote(&mut self) -> Result<(), ValueError> {
        self.materialize()
    }

    /// Invalidates the slot without releasing an external resource.
    pub fn invalidate(&mut self) {
        self.invalidate_in_place();
    }
}
