//! Small register-based interpreter for decoded PXP bytecode.

use std::fmt;

use pxp_bytecode::{Instruction, VerifiedBytecode};
use pxp_core::Value;

/// An execution failure.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum VmError {
    /// An instruction refers to a register outside the frame.
    InvalidRegister { register: u8, register_count: u8 },
    /// An instruction needs an initialized integer register.
    TypeMismatch { register: u8 },
    /// An instruction needs an initialized register value.
    InvalidValue { register: u8 },
    /// Integer addition exceeded the range of an `i64` value.
    IntegerOverflow,
    /// Execution reached the end without a return instruction.
    MissingReturn,
}

impl fmt::Display for VmError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidRegister {
                register,
                register_count,
            } => write!(
                formatter,
                "register r{register} is outside frame of {register_count}"
            ),
            Self::TypeMismatch { register } => {
                write!(formatter, "register r{register} is not an integer")
            }
            Self::InvalidValue { register } => {
                write!(formatter, "register r{register} is uninitialized")
            }
            Self::IntegerOverflow => formatter.write_str("integer addition overflowed"),
            Self::MissingReturn => formatter.write_str("program did not return a value"),
        }
    }
}

impl std::error::Error for VmError {}

fn check_register(register: u8, register_count: u8) -> Result<usize, VmError> {
    (register < register_count)
        .then_some(register as usize)
        .ok_or(VmError::InvalidRegister {
            register,
            register_count,
        })
}

fn retain(registers: &[Value], register: u8, register_count: u8) -> Result<Value, VmError> {
    let index = check_register(register, register_count)?;
    registers[index]
        .retain()
        .map_err(|_| VmError::InvalidValue { register })
}

/// Executes verified bytecode in a fresh frame with `register_count` slots.
///
/// Registers start uninitialized. Execution returns the value named by the first
/// `Return` instruction, or an error if the program has no return.
pub fn execute(bytecode: &VerifiedBytecode, register_count: u8) -> Result<Value, VmError> {
    let mut registers: Vec<Value> = (0..register_count as usize)
        .map(|_| Value::invalid())
        .collect();

    for instruction in bytecode.instructions() {
        match *instruction {
            Instruction::LoadInt { dst, value } => {
                let dst = check_register(dst, register_count)?;
                registers[dst] = Value::int(value as i64);
            }
            Instruction::AddInt { dst, lhs, rhs } => {
                let dst = check_register(dst, register_count)?;
                let lhs_value = retain(&registers, lhs, register_count)?;
                let rhs_value = retain(&registers, rhs, register_count)?;
                let lhs_value = lhs_value
                    .as_int()
                    .and_then(|value| i32::try_from(value).ok())
                    .ok_or(VmError::TypeMismatch { register: lhs })?;
                let rhs_value = rhs_value
                    .as_int()
                    .and_then(|value| i32::try_from(value).ok())
                    .ok_or(VmError::TypeMismatch { register: rhs })?;
                registers[dst] = Value::int(
                    lhs_value
                        .checked_add(rhs_value)
                        .ok_or(VmError::IntegerOverflow)? as i64,
                );
            }
            Instruction::Move { dst, src } => {
                let dst = check_register(dst, register_count)?;
                registers[dst] = retain(&registers, src, register_count)?;
            }
            Instruction::Return { src } => return retain(&registers, src, register_count),
        }
    }

    Err(VmError::MissingReturn)
}
