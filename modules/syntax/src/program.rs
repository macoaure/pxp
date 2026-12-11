//! Top-level syntax tree container.

use crate::Function;

/// A parsed program consisting of function declarations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Program {
    /// Functions in source order.
    pub functions: Vec<Function>,
}
