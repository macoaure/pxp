use core::fmt;

/// The kind stored in the low byte of [`Value`]'s type word.
#[repr(u8)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Tag {
    Null = 0,
    Bool = 1,
    Int = 2,
    Float = 3,
    Heap = 4,
    Invalid = 255,
}

/// An opaque heap identity. Storage, reference counting, and destruction live
/// outside this crate for now.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct HeapRef(u64);

impl HeapRef {
    /// Creates an identity from a slot and its generation.
    pub const fn new(slot: u32, generation: u32) -> Self {
        Self(((generation as u64) << 32) | slot as u64)
    }
}

/// Operations that need heap storage are intentionally not implemented yet.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ValueError {
    Invalid,
    Unsupported(&'static str),
}

impl fmt::Display for ValueError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Invalid => f.write_str("invalid value"),
            Self::Unsupported(operation) => write!(f, "unsupported value operation: {operation}"),
        }
    }
}

impl std::error::Error for ValueError {}

/// A PHP-like value represented by two machine words.
#[repr(C)]
pub struct Value {
    type_and_flags: u64,
    payload: u64,
}

const TAG_MASK: u64 = 0xff;

impl Value {
    pub const fn null() -> Self {
        Self::with_payload(Tag::Null, 0)
    }

    pub const fn bool(value: bool) -> Self {
        Self::with_payload(Tag::Bool, value as u64)
    }

    pub const fn int(value: i64) -> Self {
        Self::with_payload(Tag::Int, value as u64)
    }

    pub const fn float(value: f64) -> Self {
        Self::with_payload(Tag::Float, value.to_bits())
    }

    pub const fn heap(reference: HeapRef) -> Self {
        Self::with_payload(Tag::Heap, reference.0)
    }

    pub const fn invalid() -> Self {
        Self::with_payload(Tag::Invalid, 0)
    }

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

    pub const fn is_valid(&self) -> bool {
        !matches!(self.tag(), Tag::Invalid)
    }

    pub const fn as_bool(&self) -> Option<bool> {
        match self.tag() {
            Tag::Bool => Some(self.payload != 0),
            _ => None,
        }
    }

    pub const fn as_int(&self) -> Option<i64> {
        match self.tag() {
            Tag::Int => Some(self.payload as i64),
            _ => None,
        }
    }

    pub const fn as_float(&self) -> Option<f64> {
        match self.tag() {
            Tag::Float => Some(f64::from_bits(self.payload)),
            _ => None,
        }
    }

    pub const fn as_heap(&self) -> Option<HeapRef> {
        match self.tag() {
            Tag::Heap => Some(HeapRef(self.payload)),
            _ => None,
        }
    }

    /// Transfers the value and invalidates the source slot.
    pub fn move_value(&mut self) -> Result<Self, ValueError> {
        if !self.is_valid() {
            return Err(ValueError::Invalid);
        }
        let moved = Self {
            type_and_flags: self.type_and_flags,
            payload: self.payload,
        };
        self.invalidate();
        Ok(moved)
    }

    /// Acquires another logical owner. Actual heap refcounting belongs to the heap.
    pub fn retain(&self) -> Result<Self, ValueError> {
        if self.is_valid() {
            Ok(Self {
                type_and_flags: self.type_and_flags,
                payload: self.payload,
            })
        } else {
            Err(ValueError::Invalid)
        }
    }

    /// Releases this slot; heap destruction is delegated to the heap owner.
    pub fn release(&mut self) {
        self.invalidate();
    }

    pub fn borrow(&self) -> Result<&Self, ValueError> {
        self.is_valid().then_some(self).ok_or(ValueError::Invalid)
    }

    pub fn replace(&mut self, replacement: Self) -> Result<Self, ValueError> {
        if !replacement.is_valid() {
            return Err(ValueError::Invalid);
        }
        let old = core::mem::replace(self, replacement);
        Ok(old)
    }

    pub fn ensure_unique(&mut self) -> Result<(), ValueError> {
        match self.tag() {
            Tag::Heap => Err(ValueError::Unsupported("ensure_unique")),
            Tag::Invalid => Err(ValueError::Invalid),
            _ => Ok(()),
        }
    }

    pub fn separate(&self) -> Result<Self, ValueError> {
        match self.tag() {
            Tag::Heap => Err(ValueError::Unsupported("separate")),
            Tag::Invalid => Err(ValueError::Invalid),
            _ => self.retain(),
        }
    }

    /// Values have no virtual representation yet, so materialization is a no-op.
    pub fn materialize(&mut self) -> Result<(), ValueError> {
        self.is_valid().then_some(()).ok_or(ValueError::Invalid)
    }

    /// Lifetime regions are not modeled yet, so promotion is a validity check.
    pub fn promote(&mut self) -> Result<(), ValueError> {
        self.materialize()
    }

    pub fn invalidate(&mut self) {
        self.type_and_flags = Tag::Invalid as u64;
        self.payload = 0;
    }

    const fn with_payload(tag: Tag, payload: u64) -> Self {
        Self {
            type_and_flags: tag as u64,
            payload,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::mem::{align_of, size_of};

    #[test]
    fn value_has_two_words_on_64_bit_targets() {
        assert_eq!(size_of::<Value>(), 16);
        assert_eq!(align_of::<Value>(), 8);
    }

    #[test]
    fn scalar_tags_and_payloads_round_trip() {
        assert_eq!(Value::null().tag(), Tag::Null);
        assert_eq!(Value::bool(true).as_bool(), Some(true));
        assert_eq!(Value::int(-7).as_int(), Some(-7));
        assert_eq!(Value::float(1.5).as_float(), Some(1.5));
    }

    #[test]
    fn move_invalidates_the_source() {
        let mut source = Value::int(42);
        assert_eq!(source.move_value().unwrap().as_int(), Some(42));
        assert!(!source.is_valid());
        assert!(matches!(source.move_value(), Err(ValueError::Invalid)));
    }

    #[test]
    fn heap_operations_leave_unimplemented_contract_explicit() {
        let mut value = Value::heap(HeapRef::new(1, 2));
        assert!(matches!(
            value.ensure_unique(),
            Err(ValueError::Unsupported("ensure_unique"))
        ));
        assert!(matches!(
            value.separate(),
            Err(ValueError::Unsupported("separate"))
        ));
        assert!(value.materialize().is_ok());
        assert!(value.promote().is_ok());
        value.invalidate();
        assert!(matches!(value.borrow(), Err(ValueError::Invalid)));
    }
}
