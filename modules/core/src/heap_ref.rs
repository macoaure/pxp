//! Opaque heap identities used by values.

/// A stable slot and generation pair for a future typed heap.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct HeapRef(pub(crate) u64);

impl HeapRef {
    /// Creates a heap identity from a slot and generation.
    pub const fn new(slot: u32, generation: u32) -> Self {
        Self(((generation as u64) << 32) | slot as u64)
    }
}
