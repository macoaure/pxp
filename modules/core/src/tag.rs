//! Value discriminants.

/// Identifies the payload representation stored by [`crate::Value`].
#[repr(u8)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Tag {
    /// No value.
    Null = 0,
    /// A boolean value.
    Bool = 1,
    /// A signed 64-bit integer.
    Int = 2,
    /// An IEEE-754 double.
    Float = 3,
    /// An entry in the runtime heap.
    Heap = 4,
    /// An invalidated or uninitialized slot.
    Invalid = 255,
}
