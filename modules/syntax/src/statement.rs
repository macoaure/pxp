//! Statements accepted by the initial syntax tree.

use crate::Expression;

/// A statement in a PXP function body.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Statement {
    /// Returns the value of an expression.
    Return(Expression),
}
