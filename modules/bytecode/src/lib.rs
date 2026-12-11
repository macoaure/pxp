//! A small, value-independent register bytecode format.

const LOAD_INT: u8 = 1;
const ADD_INT: u8 = 2;
const MOVE: u8 = 3;
const RETURN: u8 = 4;

/// One executable bytecode instruction.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Instruction {
    LoadInt { dst: u8, value: i32 },
    AddInt { dst: u8, lhs: u8, rhs: u8 },
    Move { dst: u8, src: u8 },
    Return { src: u8 },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DecodeError {
    UnknownOpcode { word: usize, opcode: u8 },
    Truncated { word: usize },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum VerifyError {
    Decode(DecodeError),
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

/// Decodes and validates register operands against the frame register count.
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

fn word(opcode: u8, a: u8, b: u8, c: u8) -> u32 {
    u32::from_be_bytes([opcode, a, b, c])
}

fn decode_at(words: &[u32], pc: usize) -> Result<(Instruction, usize), DecodeError> {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_includes_extended_immediate() {
        let source = vec![
            Instruction::LoadInt { dst: 0, value: -42 },
            Instruction::AddInt {
                dst: 2,
                lhs: 0,
                rhs: 1,
            },
            Instruction::Move { dst: 1, src: 2 },
            Instruction::Return { src: 1 },
        ];
        assert_eq!(decode(&encode(&source)), Ok(source));
    }

    #[test]
    fn verifier_rejects_invalid_register() {
        let words = encode(&[Instruction::Move { dst: 3, src: 0 }]);
        assert_eq!(
            verify(&words, 3),
            Err(VerifyError::InvalidRegister {
                word: 0,
                register: 3,
                register_count: 3
            })
        );
    }

    #[test]
    fn decoder_rejects_truncated_extended_instruction() {
        let words = vec![word(LOAD_INT, 0, 0, 0)];
        assert_eq!(decode(&words), Err(DecodeError::Truncated { word: 0 }));
    }

    #[test]
    fn decoder_rejects_unknown_opcode() {
        assert_eq!(
            decode(&[word(0xff, 0, 0, 0)]),
            Err(DecodeError::UnknownOpcode {
                word: 0,
                opcode: 0xff
            })
        );
    }

    #[test]
    fn disassembly_is_readable() {
        let words = encode(&[
            Instruction::LoadInt { dst: 0, value: 7 },
            Instruction::AddInt {
                dst: 1,
                lhs: 0,
                rhs: 0,
            },
            Instruction::Return { src: 1 },
        ]);
        assert_eq!(
            disassemble(&words).unwrap(),
            "0000: load_int r0, 7\n0002: add_int r1, r0, r0\n0003: return r1\n"
        );
    }
}
