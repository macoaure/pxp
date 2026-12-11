//! Register-based mid-level representation.

/// A MIR program containing lowered functions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MirProgram {
    /// Functions in source order.
    pub functions: Vec<MirFunction>,
}

/// A linear register program for one function.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MirFunction {
    /// Function name.
    pub name: String,
    /// Number of virtual registers used by the function.
    pub registers: u32,
    /// Instructions in execution order.
    pub instructions: Vec<Instruction>,
}

/// A virtual register in MIR.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Register(pub u32);

/// A MIR instruction.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Instruction {
    /// Writes an integer into a register.
    Const { destination: Register, value: i64 },
    /// Adds two registers into a destination register.
    Add {
        destination: Register,
        left: Register,
        right: Register,
    },
    /// Returns a register.
    Return(Register),
}
