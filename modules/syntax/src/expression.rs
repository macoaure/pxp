//! Expressions accepted by the initial syntax tree.

/// A literal or binary expression in the PXP syntax tree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Expression {
    /// An integer literal.
    Integer(i64),
    /// A quoted string literal with its escapes decoded.
    String(String),
    /// An integer addition expression.
    Add(Box<Expression>, Box<Expression>),
}
