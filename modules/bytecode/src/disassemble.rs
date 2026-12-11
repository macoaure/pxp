//! Human-readable bytecode output.

use crate::{DecodeError, Instruction, codec::decode_at};

/// Produces one human-readable line per instruction.
pub fn disassemble(words: &[u32]) -> Result<String, DecodeError> {
    let mut output = String::new();
    let mut pc = 0;
    while pc < words.len() {
        let (instruction, width) = decode_at(words, pc)?;
        let text = match instruction {
            Instruction::LoadInt { dst, value } => format!("load_int r{dst}, {value}"),
            Instruction::AddInt { dst, lhs, rhs } => format!("add_int r{dst}, r{lhs}, r{rhs}"),
            Instruction::Move { dst, src } => format!("move r{dst}, r{src}"),
            Instruction::Return { src } => format!("return r{src}"),
        };
        output.push_str(&format!("{pc:04}: {text}\n"));
        pc += width;
    }
    Ok(output)
}
