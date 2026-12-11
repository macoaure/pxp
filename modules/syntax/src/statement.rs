//! Statements accepted by the initial syntax tree.

use crate::Expression;

/// A statement in a PXP program or function body.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Statement {
    /// Writes an expression to the program output.
    Echo(Expression),
    /// Returns the value of an expression.
    Return(Expression),
}
