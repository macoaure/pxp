//! Value-independent register bytecode primitives.

mod codec;
mod disassemble;
mod error;
mod instruction;
mod verify;

pub use codec::{decode, encode};
pub use disassemble::disassemble;
pub use error::{DecodeError, VerifyError};
pub use instruction::Instruction;
pub use verify::{VerifiedBytecode, verify};
