//! Request-local accounting for runtime-owned temporary memory.

mod budget;
mod heap;
mod roots;

pub use budget::{AllocationDomain, MemoryBudget, MemoryError, Reservation};
pub use heap::{CollectionStats, Handle, Heap, HeapError, WeakHandle};
pub use roots::RootStack;
