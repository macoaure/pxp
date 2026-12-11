//! Function declarations in the syntax tree.

use crate::Statement;

/// A named function and its ordered statements.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Function {
    /// Source-level function name.
    pub name: String,
    /// Statements executed by the function.
    pub body: Vec<Statement>,
}
