//! Top-level syntax tree container.

use crate::{Function, Statement};

/// A parsed program consisting of top-level statements and function declarations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Program {
    /// Top-level statements in source order.
    pub statements: Vec<Statement>,
    /// Functions in source order.
    pub functions: Vec<Function>,
}
