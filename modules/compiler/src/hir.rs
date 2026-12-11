//! High-level representation after syntax resolution.

/// A program in high-level intermediate representation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HirProgram {
    /// Functions in source order.
    pub functions: Vec<HirFunction>,
}

/// A resolved function in high-level intermediate representation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HirFunction {
    /// Function name.
    pub name: String,
    /// Resolved statements.
    pub body: Vec<HirStatement>,
}

/// A statement in high-level intermediate representation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HirStatement {
    /// Returns an expression result.
    Return(HirExpression),
}

/// An expression with syntax-level details normalized.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HirExpression {
    /// An integer value.
    Integer(i64),
    /// Adds two expressions.
    Add(Box<HirExpression>, Box<HirExpression>),
}
