//! Lowering passes between syntax, HIR and MIR.

use pxp_syntax::{Expression, Program, Statement};

use crate::{
    HirExpression, HirFunction, HirProgram, HirStatement, Instruction, MirFunction, MirProgram,
    Register,
};

/// An error produced while lowering MIR to the bytecode format.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BytecodeLoweringError {
    /// The function uses more registers than the bytecode frame can address.
    RegisterCountOutOfRange { register_count: u32 },
    /// An instruction refers to a register outside the function's frame.
    InvalidRegister {
        instruction: usize,
        register: Register,
        register_count: u32,
    },
    /// An integer cannot be represented by the bytecode's signed 32-bit value.
    IntegerOutOfRange { instruction: usize, value: i64 },
}

impl std::fmt::Display for BytecodeLoweringError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::RegisterCountOutOfRange { register_count } => {
                write!(
                    formatter,
                    "register count {register_count} does not fit in bytecode"
                )
            }
            Self::InvalidRegister {
                instruction,
                register,
                register_count,
            } => write!(
                formatter,
                "instruction {instruction} refers to register {} outside frame of {register_count} registers",
                register.0
            ),
            Self::IntegerOutOfRange { instruction, value } => write!(
                formatter,
                "integer {value} at instruction {instruction} does not fit in bytecode"
            ),
        }
    }
}

impl std::error::Error for BytecodeLoweringError {}

/// Lowers one MIR function into encoded register bytecode.
pub fn lower_to_bytecode(function: &MirFunction) -> Result<Vec<u32>, BytecodeLoweringError> {
    if function.registers > u8::MAX as u32 {
        return Err(BytecodeLoweringError::RegisterCountOutOfRange {
            register_count: function.registers,
        });
    }

    let mut instructions = Vec::with_capacity(function.instructions.len());
    for (index, instruction) in function.instructions.iter().enumerate() {
        let instruction = match instruction {
            Instruction::Const { destination, value } => pxp_bytecode::Instruction::LoadInt {
                dst: bytecode_register(function, index, *destination)?,
                value: i32::try_from(*value).map_err(|_| {
                    BytecodeLoweringError::IntegerOutOfRange {
                        instruction: index,
                        value: *value,
                    }
                })?,
            },
            Instruction::Add {
                destination,
                left,
                right,
            } => pxp_bytecode::Instruction::AddInt {
                dst: bytecode_register(function, index, *destination)?,
                lhs: bytecode_register(function, index, *left)?,
                rhs: bytecode_register(function, index, *right)?,
            },
            Instruction::Return(register) => pxp_bytecode::Instruction::Return {
                src: bytecode_register(function, index, *register)?,
            },
        };
        instructions.push(instruction);
    }

    Ok(pxp_bytecode::encode(&instructions))
}

fn bytecode_register(
    function: &MirFunction,
    instruction: usize,
    register: Register,
) -> Result<u8, BytecodeLoweringError> {
    if register.0 >= function.registers {
        return Err(BytecodeLoweringError::InvalidRegister {
            instruction,
            register,
            register_count: function.registers,
        });
    }
    Ok(register.0 as u8)
}

/// Lowers syntax nodes into the normalized high-level representation.
pub fn lower_to_hir(program: &Program) -> HirProgram {
    HirProgram {
        functions: program
            .functions
            .iter()
            .map(lower_function_to_hir)
            .collect(),
    }
}

fn lower_function_to_hir(function: &pxp_syntax::Function) -> HirFunction {
    HirFunction {
        name: function.name.clone(),
        body: function.body.iter().map(lower_statement_to_hir).collect(),
    }
}

fn lower_statement_to_hir(statement: &Statement) -> HirStatement {
    match statement {
        Statement::Return(expression) => HirStatement::Return(lower_expression_to_hir(expression)),
        Statement::Echo(_) => unreachable!("top-level echo is not lowered as a function statement"),
    }
}

fn lower_expression_to_hir(expression: &Expression) -> HirExpression {
    match expression {
        Expression::Integer(value) => HirExpression::Integer(*value),
        Expression::String(_) => unreachable!("strings are not lowered yet"),
        Expression::Add(left, right) => HirExpression::Add(
            Box::new(lower_expression_to_hir(left)),
            Box::new(lower_expression_to_hir(right)),
        ),
    }
}

/// Lowers HIR into linear MIR instructions and virtual registers.
pub fn lower_to_mir(program: &HirProgram) -> MirProgram {
    MirProgram {
        functions: program
            .functions
            .iter()
            .map(lower_function_to_mir)
            .collect(),
    }
}

fn lower_function_to_mir(function: &HirFunction) -> MirFunction {
    let mut lowering = MirLowering::default();
    for statement in &function.body {
        let HirStatement::Return(expression) = statement;
        let value = lowering.expression(expression);
        lowering.instructions.push(Instruction::Return(value));
    }
    MirFunction {
        name: function.name.clone(),
        registers: lowering.next_register,
        instructions: lowering.instructions,
    }
}

#[derive(Default)]
struct MirLowering {
    instructions: Vec<Instruction>,
    next_register: u32,
}

impl MirLowering {
    fn fresh_register(&mut self) -> Register {
        let register = Register(self.next_register);
        self.next_register += 1;
        register
    }

    fn expression(&mut self, expression: &HirExpression) -> Register {
        match expression {
            HirExpression::Integer(value) => {
                let destination = self.fresh_register();
                self.instructions.push(Instruction::Const {
                    destination,
                    value: *value,
                });
                destination
            }
            HirExpression::Add(left, right) => {
                let left = self.expression(left);
                let right = self.expression(right);
                let destination = self.fresh_register();
                self.instructions.push(Instruction::Add {
                    destination,
                    left,
                    right,
                });
                destination
            }
        }
    }
}
