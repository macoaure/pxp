//! Register bytecode instruction definitions.

/// One executable register bytecode instruction.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Instruction {
    /// Loads a signed 32-bit integer into a register.
    LoadInt { dst: u8, value: i32 },
    /// Adds two registers into a destination register.
    AddInt { dst: u8, lhs: u8, rhs: u8 },
    /// Copies one register into another.
    Move { dst: u8, src: u8 },
    /// Returns a register from the current function.
    Return { src: u8 },
}
