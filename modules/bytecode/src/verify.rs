//! Structural and initialization validation for executable bytecode.

use crate::{Instruction, VerifyError, codec::decode_at};

/// Bytecode that has passed decoding, register, control-flow, and initialization checks.
///
/// The instruction slice is safe for a VM to consume without repeating those structural checks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VerifiedBytecode {
    instructions: Vec<Instruction>,
    register_count: u8,
}

impl VerifiedBytecode {
    /// Returns the checked instructions in execution order.
    pub fn instructions(&self) -> &[Instruction] {
        &self.instructions
    }

    /// Returns the register count checked during verification.
    pub fn register_count(&self) -> u8 {
        self.register_count
    }
}

/// Decodes and validates bytecode against a frame register count.
pub fn verify(words: &[u32], register_count: u8) -> Result<VerifiedBytecode, VerifyError> {
    let mut pc = 0;
    let mut instructions = Vec::new();
    let mut initialized = [false; 256];
    let mut returned = false;
    while pc < words.len() {
        let (instruction, width) = decode_at(words, pc)?;
        if returned {
            return Err(VerifyError::InstructionAfterReturn { word: pc });
        }

        match &instruction {
            Instruction::LoadInt { dst, .. } => {
                check_register(*dst, pc, register_count)?;
                initialized[*dst as usize] = true;
            }
            Instruction::AddInt { dst, lhs, rhs } => {
                check_registers(&[*dst, *lhs, *rhs], pc, register_count)?;
                check_initialized(&initialized, *lhs, pc)?;
                check_initialized(&initialized, *rhs, pc)?;
                initialized[*dst as usize] = true;
            }
            Instruction::Move { dst, src } => {
                check_registers(&[*dst, *src], pc, register_count)?;
                check_initialized(&initialized, *src, pc)?;
                initialized[*dst as usize] = true;
            }
            Instruction::Return { src } => {
                check_register(*src, pc, register_count)?;
                check_initialized(&initialized, *src, pc)?;
                returned = true;
            }
        }
        instructions.push(instruction);
        pc += width;
    }
    if !returned {
        return Err(VerifyError::MissingReturn);
    }
    Ok(VerifiedBytecode {
        instructions,
        register_count,
    })
}

fn check_registers(registers: &[u8], word: usize, register_count: u8) -> Result<(), VerifyError> {
    for &register in registers {
        check_register(register, word, register_count)?;
    }
    Ok(())
}

fn check_register(register: u8, word: usize, register_count: u8) -> Result<(), VerifyError> {
    if register >= register_count {
        return Err(VerifyError::InvalidRegister {
            word,
            register,
            register_count,
        });
    }
    Ok(())
}

fn check_initialized(
    initialized: &[bool; 256],
    register: u8,
    word: usize,
) -> Result<(), VerifyError> {
    if !initialized[register as usize] {
        return Err(VerifyError::UninitializedRegister { word, register });
    }
    Ok(())
}
