//! Bytecode decoding and validation errors.

/// An error found while decoding encoded words.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DecodeError {
    /// The opcode is not supported.
    UnknownOpcode { word: usize, opcode: u8 },
    /// An instruction is missing an extension word.
    Truncated { word: usize },
}

/// An error found while validating decoded bytecode.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum VerifyError {
    /// The encoded stream could not be decoded.
    Decode(DecodeError),
    /// An instruction refers to a register outside the frame.
    InvalidRegister {
        word: usize,
        register: u8,
        register_count: u8,
    },
}

impl From<DecodeError> for VerifyError {
    fn from(error: DecodeError) -> Self {
        Self::Decode(error)
    }
}
