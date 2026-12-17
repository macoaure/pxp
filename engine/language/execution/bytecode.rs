use crate::language::memory::{AllocationDomain, MemoryBudget, Reservation};
use crate::language::syntax::syntax_tree::Expression;

#[derive(Debug, Clone, Copy)]
pub(super) enum Instruction {
    LoadInteger {
        destination: usize,
        value: i64,
    },
    LoadFloat {
        destination: usize,
        value: f64,
    },
    Negate {
        destination: usize,
        source: usize,
    },
    Add {
        destination: usize,
        left: usize,
        right: usize,
    },
    Subtract {
        destination: usize,
        left: usize,
        right: usize,
    },
    Multiply {
        destination: usize,
        left: usize,
        right: usize,
    },
    Divide {
        destination: usize,
        left: usize,
        right: usize,
    },
    Modulo {
        destination: usize,
        left: usize,
        right: usize,
    },
}

#[derive(Debug)]
pub(super) struct Program {
    pub instructions: Vec<Instruction>,
    pub register_count: usize,
    pub result: usize,
    _memory: Reservation,
}

pub(super) fn compile(expression: &Expression, budget: &MemoryBudget) -> Result<Program, String> {
    let capacity = instruction_count(expression)?;
    let bytes = capacity
        .checked_mul(std::mem::size_of::<Instruction>())
        .ok_or_else(|| "execution memory limit exceeded".to_owned())?;
    let memory = budget
        .reserve_in(AllocationDomain::Bytecode, bytes)
        .map_err(|error| error.to_string())?;
    let mut instructions = Vec::new();
    instructions
        .try_reserve_exact(capacity)
        .map_err(|_| "unable to allocate bytecode".to_owned())?;
    let result = lower(expression, &mut instructions)?;
    Ok(Program {
        register_count: instructions.len(),
        instructions,
        result,
        _memory: memory,
    })
}

fn instruction_count(expression: &Expression) -> Result<usize, String> {
    let children = match expression {
        Expression::Integer(_) | Expression::Float(_) => return Ok(1),
        Expression::Unary { operand, .. } => instruction_count(operand)?,
        Expression::Binary { left, right, .. } => instruction_count(left)?
            .checked_add(instruction_count(right)?)
            .ok_or_else(|| "execution memory limit exceeded".to_owned())?,
        Expression::Null
        | Expression::Boolean(_)
        | Expression::String(_)
        | Expression::Variable(_)
        | Expression::Assign { .. }
        | Expression::Unsupported(_) => {
            let description = format!("{expression:?}");
            return Err(format!("unsupported expression: {description}"));
        }
    };
    children
        .checked_add(1)
        .ok_or_else(|| "execution memory limit exceeded".to_owned())
}

fn lower(expression: &Expression, instructions: &mut Vec<Instruction>) -> Result<usize, String> {
    let destination = instructions.len();
    match expression {
        Expression::Integer(value) => instructions.push(Instruction::LoadInteger {
            destination,
            value: *value,
        }),
        Expression::Float(value) => instructions.push(Instruction::LoadFloat {
            destination,
            value: *value,
        }),
        Expression::Unary { operator, operand } => {
            if operator != "+" && operator != "-" {
                return Err(format!("unsupported unary operator: {operator}"));
            }
            let source = lower(operand, instructions)?;
            if operator == "+" {
                return Ok(source);
            }
            let destination = instructions.len();
            instructions.push(Instruction::Negate {
                destination,
                source,
            });
        }
        Expression::Binary {
            operator,
            left,
            right,
        } => {
            let left = lower(left, instructions)?;
            let right = lower(right, instructions)?;
            let destination = instructions.len();
            let instruction = match operator.as_str() {
                "+" => Instruction::Add {
                    destination,
                    left,
                    right,
                },
                "-" => Instruction::Subtract {
                    destination,
                    left,
                    right,
                },
                "*" => Instruction::Multiply {
                    destination,
                    left,
                    right,
                },
                "/" => Instruction::Divide {
                    destination,
                    left,
                    right,
                },
                "%" => Instruction::Modulo {
                    destination,
                    left,
                    right,
                },
                _ => return Err(format!("unsupported binary operator: {operator}")),
            };
            instructions.push(instruction);
        }
        Expression::Null
        | Expression::Boolean(_)
        | Expression::String(_)
        | Expression::Variable(_)
        | Expression::Assign { .. }
        | Expression::Unsupported(_) => {
            let description = format!("{expression:?}");
            return Err(format!("unsupported expression: {description}"));
        }
    }
    Ok(instructions.len() - 1)
}
