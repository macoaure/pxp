//! Encoding and decoding of 32-bit bytecode words.

use crate::{DecodeError, Instruction};

const LOAD_INT: u8 = 1;
const ADD_INT: u8 = 2;
const MOVE: u8 = 3;
const RETURN: u8 = 4;

/// Encodes instructions into 32-bit words.
pub fn encode(instructions: &[Instruction]) -> Vec<u32> {
    instructions
        .iter()
        .flat_map(|instruction| match *instruction {
            Instruction::LoadInt { dst, value } => [word(LOAD_INT, dst, 0, 0), value as u32]
                .into_iter()
                .collect::<Vec<_>>(),
            Instruction::AddInt { dst, lhs, rhs } => vec![word(ADD_INT, dst, lhs, rhs)],
            Instruction::Move { dst, src } => vec![word(MOVE, dst, src, 0)],
            Instruction::Return { src } => vec![word(RETURN, src, 0, 0)],
        })
        .collect()
}

/// Decodes all words, rejecting unknown opcodes and missing extension words.
pub fn decode(words: &[u32]) -> Result<Vec<Instruction>, DecodeError> {
    let mut instructions = Vec::new();
    let mut pc = 0;
    while pc < words.len() {
        let (instruction, width) = decode_at(words, pc)?;
        instructions.push(instruction);
        pc += width;
    }
    Ok(instructions)
}

pub(crate) fn decode_at(words: &[u32], pc: usize) -> Result<(Instruction, usize), DecodeError> {
    let [opcode, a, b, c] = words[pc].to_be_bytes();
    let instruction = match opcode {
        LOAD_INT => {
            let value = *words
                .get(pc + 1)
                .ok_or(DecodeError::Truncated { word: pc })? as i32;
            (Instruction::LoadInt { dst: a, value }, 2)
        }
        ADD_INT => (
            Instruction::AddInt {
                dst: a,
                lhs: b,
                rhs: c,
            },
            1,
        ),
        MOVE => (Instruction::Move { dst: a, src: b }, 1),
        RETURN => (Instruction::Return { src: a }, 1),
        opcode => return Err(DecodeError::UnknownOpcode { word: pc, opcode }),
    };
    Ok(instruction)
}

fn word(opcode: u8, a: u8, b: u8, c: u8) -> u32 {
    u32::from_be_bytes([opcode, a, b, c])
}
