//! Structural bytecode validation.

use crate::{Instruction, VerifyError, codec::decode_at};

/// Decodes and validates register operands against a frame register count.
pub fn verify(words: &[u32], register_count: u8) -> Result<Vec<Instruction>, VerifyError> {
    let mut pc = 0;
    let mut instructions = Vec::new();
    while pc < words.len() {
        let (instruction, width) = decode_at(words, pc)?;
        let registers = match instruction {
            Instruction::LoadInt { dst, .. } => vec![dst],
            Instruction::AddInt { dst, lhs, rhs } => vec![dst, lhs, rhs],
            Instruction::Move { dst, src } => vec![dst, src],
            Instruction::Return { src } => vec![src],
        };
        for register in registers {
            if register >= register_count {
                return Err(VerifyError::InvalidRegister {
                    word: pc,
                    register,
                    register_count,
                });
            }
        }
        instructions.push(instruction);
        pc += width;
    }
    Ok(instructions)
}
