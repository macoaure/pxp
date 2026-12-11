//! Small, representation-level runtime primitives for PXP.

mod error;
mod heap_ref;
mod ownership;
mod tag;
mod value;

pub use error::ValueError;
pub use heap_ref::HeapRef;
pub use tag::Tag;
pub use value::Value;
