//! Errors returned by value operations.

use core::fmt;

/// A value operation failed before a real heap implementation exists.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ValueError {
    /// The slot was invalidated.
    Invalid,
    /// The operation needs a heap policy not implemented yet.
    Unsupported(&'static str),
}

impl fmt::Display for ValueError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Invalid => formatter.write_str("invalid value"),
            Self::Unsupported(operation) => {
                write!(formatter, "unsupported value operation: {operation}")
            }
        }
    }
}

impl std::error::Error for ValueError {}
