//! Statement bytecode compilation and execution for the Phase 1 subset.

use std::collections::HashMap;

use crate::language::{
    memory::{AllocationDomain, MemoryBudget, Reservation},
    syntax::syntax_tree::{Expression, Statement},
};

use super::{numeric, values::Value};

#[derive(Debug)]
enum Instruction {
    Evaluate(Expression),
    Echo(Vec<Expression>),
    Jump(usize),
    JumpIfFalse {
        condition: Expression,
        target: usize,
    },
}

struct Program {
    instructions: Vec<Instruction>,
    _memory: Reservation,
}

struct LoopPatches {
    breaks: Vec<usize>,
    continues: Vec<usize>,
}

pub(super) fn execute(source: &str, budget: &MemoryBudget) -> Result<String, String> {
    let statements = crate::language::syntax::syntax_tree::parse_program(source)?;
    let program = compile(&statements, budget)?;
    verify(&program.instructions)?;
    run(&program.instructions)
}

fn compile(statements: &[Statement], budget: &MemoryBudget) -> Result<Program, String> {
    let capacity = instruction_count(statements)?;
    let bytes = capacity
        .checked_mul(std::mem::size_of::<Instruction>())
        .ok_or_else(|| "execution memory limit exceeded".to_owned())?;
    let memory = budget
        .reserve_in(AllocationDomain::Bytecode, bytes)
        .map_err(|e| e.to_string())?;
    let mut compiler = Compiler {
        instructions: Vec::new(),
        loops: Vec::new(),
    };
    compiler
        .instructions
        .try_reserve_exact(capacity)
        .map_err(|_| "unable to allocate bytecode".to_owned())?;
    compiler.compile_statements(statements)?;
    Ok(Program {
        instructions: compiler.instructions,
        _memory: memory,
    })
}

fn instruction_count(statements: &[Statement]) -> Result<usize, String> {
    statements.iter().try_fold(0usize, |total, statement| {
        total
            .checked_add(statement_instruction_count(statement)?)
            .ok_or_else(|| "execution memory limit exceeded".to_owned())
    })
}

fn statement_instruction_count(statement: &Statement) -> Result<usize, String> {
    match statement {
        Statement::Echo(_) | Statement::Expression(_) | Statement::Break | Statement::Continue => {
            Ok(1)
        }
        Statement::If {
            branches,
            otherwise,
        } => {
            let mut count = instruction_count(otherwise)?;
            for (_, body) in branches {
                count = count
                    .checked_add(instruction_count(body)?)
                    .and_then(|n| n.checked_add(2))
                    .ok_or_else(|| "execution memory limit exceeded".to_owned())?;
            }
            Ok(count)
        }
        Statement::While { body, .. } => instruction_count(body)?
            .checked_add(2)
            .ok_or_else(|| "execution memory limit exceeded".to_owned()),
        Statement::For {
            initializers,
            condition,
            increments,
            body,
        } => initializers
            .len()
            .checked_add(increments.len())
            .and_then(|n| n.checked_add(instruction_count(body).ok()?))
            .and_then(|n| n.checked_add(usize::from(condition.is_some()) + 1))
            .ok_or_else(|| "execution memory limit exceeded".to_owned()),
    }
}

struct Compiler {
    instructions: Vec<Instruction>,
    loops: Vec<LoopPatches>,
}

impl Compiler {
    fn compile_statements(&mut self, statements: &[Statement]) -> Result<(), String> {
        for statement in statements {
            self.compile_statement(statement)?;
        }
        Ok(())
    }

    fn compile_statement(&mut self, statement: &Statement) -> Result<(), String> {
        match statement {
            Statement::Echo(expressions) => self
                .instructions
                .push(Instruction::Echo(expressions.clone())),
            Statement::Expression(expression) => self
                .instructions
                .push(Instruction::Evaluate(expression.clone())),
            Statement::If {
                branches,
                otherwise,
            } => {
                let mut ends = Vec::new();
                for (condition, body) in branches {
                    let test = self.instructions.len();
                    self.instructions.push(Instruction::JumpIfFalse {
                        condition: condition.clone(),
                        target: usize::MAX,
                    });
                    self.compile_statements(body)?;
                    ends.push(self.instructions.len());
                    self.instructions.push(Instruction::Jump(usize::MAX));
                    let next = self.instructions.len();
                    self.instructions[test] = Instruction::JumpIfFalse {
                        condition: condition.clone(),
                        target: next,
                    };
                }
                self.compile_statements(otherwise)?;
                let end = self.instructions.len();
                for jump in ends {
                    self.instructions[jump] = Instruction::Jump(end);
                }
            }
            Statement::While { condition, body } => {
                let start = self.instructions.len();
                let test = self.instructions.len();
                self.instructions.push(Instruction::JumpIfFalse {
                    condition: condition.clone(),
                    target: usize::MAX,
                });
                self.loops.push(LoopPatches {
                    breaks: Vec::new(),
                    continues: Vec::new(),
                });
                self.compile_statements(body)?;
                self.instructions.push(Instruction::Jump(start));
                let end = self.instructions.len();
                self.instructions[test] = Instruction::JumpIfFalse {
                    condition: condition.clone(),
                    target: end,
                };
                let patches = self.loops.pop().expect("loop context");
                self.patch_loop(patches, start, end);
            }
            Statement::For {
                initializers,
                condition,
                increments,
                body,
            } => {
                for expression in initializers {
                    self.instructions
                        .push(Instruction::Evaluate(expression.clone()));
                }
                let start = self.instructions.len();
                let test = condition.as_ref().map(|condition| {
                    let index = self.instructions.len();
                    self.instructions.push(Instruction::JumpIfFalse {
                        condition: condition.clone(),
                        target: usize::MAX,
                    });
                    index
                });
                self.loops.push(LoopPatches {
                    breaks: Vec::new(),
                    continues: Vec::new(),
                });
                self.compile_statements(body)?;
                let increment_start = self.instructions.len();
                let patches = self.loops.pop().expect("loop context");
                self.patch_jumps(patches.continues, increment_start);
                for expression in increments {
                    self.instructions
                        .push(Instruction::Evaluate(expression.clone()));
                }
                self.instructions.push(Instruction::Jump(start));
                let end = self.instructions.len();
                if let Some(test) = test {
                    self.instructions[test] = Instruction::JumpIfFalse {
                        condition: condition.clone().unwrap(),
                        target: end,
                    };
                }
                self.patch_jumps(patches.breaks, end);
            }
            Statement::Break => {
                let loop_context = self
                    .loops
                    .last_mut()
                    .ok_or_else(|| "break outside a loop".to_owned())?;
                loop_context.breaks.push(self.instructions.len());
                self.instructions.push(Instruction::Jump(usize::MAX));
            }
            Statement::Continue => {
                let loop_context = self
                    .loops
                    .last_mut()
                    .ok_or_else(|| "continue outside a loop".to_owned())?;
                loop_context.continues.push(self.instructions.len());
                self.instructions.push(Instruction::Jump(usize::MAX));
            }
        }
        Ok(())
    }

    fn patch_loop(&mut self, patches: LoopPatches, continue_target: usize, end: usize) {
        self.patch_jumps(patches.breaks, end);
        self.patch_jumps(patches.continues, continue_target);
    }

    fn patch_jumps(&mut self, jumps: Vec<usize>, target: usize) {
        for index in jumps {
            self.instructions[index] = Instruction::Jump(target);
        }
    }
}

fn verify(instructions: &[Instruction]) -> Result<(), String> {
    for instruction in instructions {
        let target = match instruction {
            Instruction::Jump(target) | Instruction::JumpIfFalse { target, .. } => Some(*target),
            _ => None,
        };
        if target.is_some_and(|target| target > instructions.len()) {
            return Err("invalid bytecode jump destination".into());
        }
    }
    Ok(())
}

fn run(instructions: &[Instruction]) -> Result<String, String> {
    let mut variables = HashMap::<String, Value>::new();
    let mut output = String::new();
    let mut pc = 0;
    while let Some(instruction) = instructions.get(pc) {
        match instruction {
            Instruction::Evaluate(expression) => {
                eval(expression, &mut variables)?;
                pc += 1;
            }
            Instruction::Echo(expressions) => {
                for expression in expressions {
                    output.push_str(&eval(expression, &mut variables)?.to_string());
                }
                pc += 1;
            }
            Instruction::Jump(target) => pc = *target,
            Instruction::JumpIfFalse { condition, target } => {
                if eval(condition, &mut variables)?.is_truthy() {
                    pc += 1;
                } else {
                    pc = *target;
                }
            }
        }
    }
    Ok(output)
}

fn eval(expression: &Expression, variables: &mut HashMap<String, Value>) -> Result<Value, String> {
    match expression {
        Expression::Null => Ok(Value::Null),
        Expression::Boolean(value) => Ok(Value::Boolean(*value)),
        Expression::Integer(value) => Ok(Value::Integer(*value)),
        Expression::Float(value) if value.is_finite() => Ok(Value::Float(*value)),
        Expression::Float(_) => Err("non-finite float".into()),
        Expression::String(value) => Ok(Value::String(value.clone())),
        Expression::Variable(name) => variables
            .get(name)
            .cloned()
            .ok_or_else(|| format!("undefined variable: ${name}")),
        Expression::Assign { name, value } => {
            let value = eval(value, variables)?;
            variables.insert(name.clone(), value.clone());
            Ok(value)
        }
        Expression::Unary { operator, operand } => {
            let value = eval(operand, variables)?;
            match operator.as_str() {
                "!" => Ok(Value::Boolean(!value.is_truthy())),
                "+" if matches!(value, Value::Integer(_) | Value::Float(_)) => Ok(value),
                "-" => numeric::negate(value),
                _ => Err(format!("unsupported unary operator or operand: {operator}")),
            }
        }
        Expression::Binary {
            operator,
            left,
            right,
        } => {
            let left = eval(left, variables)?;
            if operator == "&&" && !left.is_truthy() {
                return Ok(Value::Boolean(false));
            }
            if operator == "||" && left.is_truthy() {
                return Ok(Value::Boolean(true));
            }
            let right = eval(right, variables)?;
            match operator.as_str() {
                "+" => numeric::add(left, right),
                "-" => numeric::subtract(left, right),
                "*" => numeric::multiply(left, right),
                "/" => numeric::divide(left, right),
                "%" => numeric::modulo(left, right),
                "." => Ok(Value::String(format!("{left}{right}"))),
                "&&" | "||" => Ok(Value::Boolean(right.is_truthy())),
                "===" | "!==" => {
                    let equal = left == right;
                    Ok(Value::Boolean(if operator == "===" {
                        equal
                    } else {
                        !equal
                    }))
                }
                "==" | "!=" => {
                    if std::mem::discriminant(&left) != std::mem::discriminant(&right) {
                        return Err("mixed-type comparison is unsupported".into());
                    }
                    let equal = left == right;
                    Ok(Value::Boolean(if operator == "==" {
                        equal
                    } else {
                        !equal
                    }))
                }
                "<" | "<=" | ">" | ">=" => compare(left, right, operator),
                _ => Err(format!("unsupported binary operator: {operator}")),
            }
        }
        Expression::Unsupported(description) => {
            Err(format!("unsupported expression: {description}"))
        }
    }
}

fn compare(left: Value, right: Value, operator: &str) -> Result<Value, String> {
    let ordering = match (&left, &right) {
        (Value::Integer(a), Value::Integer(b)) => a.partial_cmp(b),
        (Value::Float(a), Value::Float(b)) => a.partial_cmp(b),
        (Value::String(a), Value::String(b)) => a.partial_cmp(b),
        (Value::Boolean(a), Value::Boolean(b)) => a.partial_cmp(b),
        (Value::Null, Value::Null) => Some(std::cmp::Ordering::Equal),
        _ => return Err("mixed-type comparison is unsupported".into()),
    }
    .ok_or_else(|| "comparison with non-finite float".to_owned())?;
    Ok(Value::Boolean(match operator {
        "<" => ordering.is_lt(),
        "<=" => !ordering.is_gt(),
        ">" => ordering.is_gt(),
        ">=" => !ordering.is_lt(),
        _ => unreachable!(),
    }))
}
