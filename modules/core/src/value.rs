//! The fixed-size value representation.

use crate::{HeapRef, Tag};

const TAG_MASK: u64 = 0xff;

/// A PHP-like value represented by two machine words.
#[repr(C)]
pub struct Value {
    type_and_flags: u64,
    payload: u64,
}

impl Value {
    /// Creates the null value.
    pub const fn null() -> Self {
        Self::with_payload(Tag::Null, 0)
    }

    /// Creates a boolean value.
    pub const fn bool(value: bool) -> Self {
        Self::with_payload(Tag::Bool, value as u64)
    }

    /// Creates an integer value.
    pub const fn int(value: i64) -> Self {
        Self::with_payload(Tag::Int, value as u64)
    }

    /// Creates a floating-point value.
    pub const fn float(value: f64) -> Self {
        Self::with_payload(Tag::Float, value.to_bits())
    }

    /// Creates a heap-backed value.
    pub const fn heap(reference: HeapRef) -> Self {
        Self::with_payload(Tag::Heap, reference.0)
    }

    /// Creates an invalidated value slot.
    pub const fn invalid() -> Self {
        Self::with_payload(Tag::Invalid, 0)
    }

    /// Returns the stored value tag.
    pub const fn tag(&self) -> Tag {
        match (self.type_and_flags & TAG_MASK) as u8 {
            0 => Tag::Null,
            1 => Tag::Bool,
            2 => Tag::Int,
            3 => Tag::Float,
            4 => Tag::Heap,
            _ => Tag::Invalid,
        }
    }

    /// Returns whether this slot contains a usable value.
    pub const fn is_valid(&self) -> bool {
        !matches!(self.tag(), Tag::Invalid)
    }

    /// Reads a boolean without coercion.
    pub const fn as_bool(&self) -> Option<bool> {
        match self.tag() {
            Tag::Bool => Some(self.payload != 0),
            _ => None,
        }
    }

    /// Reads an inline integer without coercion or acquiring ownership.
    pub const fn as_int(&self) -> Option<i64> {
        if self.type_and_flags & TAG_MASK == Tag::Int as u64 {
            Some(self.payload as i64)
        } else {
            None
        }
    }

    /// Reads a float without coercion.
    pub const fn as_float(&self) -> Option<f64> {
        match self.tag() {
            Tag::Float => Some(f64::from_bits(self.payload)),
            _ => None,
        }
    }

    /// Reads an opaque heap identity.
    pub const fn as_heap(&self) -> Option<HeapRef> {
        match self.tag() {
            Tag::Heap => Some(HeapRef(self.payload)),
            _ => None,
        }
    }

    pub(crate) const fn with_payload(tag: Tag, payload: u64) -> Self {
        Self {
            type_and_flags: tag as u64,
            payload,
        }
    }

    pub(crate) const fn raw_payload(&self) -> u64 {
        self.payload
    }

    pub(crate) fn invalidate_in_place(&mut self) {
        self.type_and_flags = Tag::Invalid as u64;
        self.payload = 0;
    }
}
