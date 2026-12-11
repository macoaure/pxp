//! Explicit AST -> HIR -> MIR lowering for the initial language subset.

use pxp_syntax::{Expression, Program, Statement};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HirProgram {
    pub functions: Vec<HirFunction>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HirFunction {
    pub name: String,
    pub body: Vec<HirStatement>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HirStatement {
    Return(HirExpression),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HirExpression {
    Integer(i64),
    Add(Box<HirExpression>, Box<HirExpression>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MirProgram {
    pub functions: Vec<MirFunction>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MirFunction {
    pub name: String,
    pub registers: u32,
    pub instructions: Vec<Instruction>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Register(pub u32);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Instruction {
    Const {
        destination: Register,
        value: i64,
    },
    Add {
        destination: Register,
        left: Register,
        right: Register,
    },
    Return(Register),
}

/// Lowers syntax nodes into the normalized high-level representation.
pub fn lower_to_hir(program: &Program) -> HirProgram {
    HirProgram {
        functions: program
            .functions
            .iter()
            .map(|function| HirFunction {
                name: function.name.clone(),
                body: function
                    .body
                    .iter()
                    .map(|statement| match statement {
                        Statement::Return(expression) => {
                            HirStatement::Return(lower_expression(expression))
                        }
                    })
                    .collect(),
            })
            .collect(),
    }
}

fn lower_expression(expression: &Expression) -> HirExpression {
    match expression {
        Expression::Integer(value) => HirExpression::Integer(*value),
        Expression::Add(left, right) => HirExpression::Add(
            Box::new(lower_expression(left)),
            Box::new(lower_expression(right)),
        ),
    }
}

/// Lowers HIR expressions into linear MIR instructions and virtual registers.
pub fn lower_to_mir(program: &HirProgram) -> MirProgram {
    MirProgram {
        functions: program.functions.iter().map(lower_function).collect(),
    }
}

fn lower_function(function: &HirFunction) -> MirFunction {
    let mut lowering = MirLowering {
        instructions: Vec::new(),
        next_register: 0,
    };

    for statement in &function.body {
        match statement {
            HirStatement::Return(expression) => {
                let value = lowering.lower_expression(expression);
                lowering.instructions.push(Instruction::Return(value));
            }
        }
    }

    MirFunction {
        name: function.name.clone(),
        registers: lowering.next_register,
        instructions: lowering.instructions,
    }
}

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

    fn lower_expression(&mut self, expression: &HirExpression) -> Register {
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
                let left = self.lower_expression(left);
                let right = self.lower_expression(right);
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

#[cfg(test)]
mod tests {
    use super::*;

    fn source() -> Program {
        Program {
            functions: vec![pxp_syntax::Function {
                name: "main".into(),
                body: vec![Statement::Return(Expression::Add(
                    Box::new(Expression::Integer(20)),
                    Box::new(Expression::Integer(22)),
                ))],
            }],
        }
    }

    #[test]
    fn lowers_ast_to_hir() {
        assert_eq!(
            lower_to_hir(&source()),
            HirProgram {
                functions: vec![HirFunction {
                    name: "main".into(),
                    body: vec![HirStatement::Return(HirExpression::Add(
                        Box::new(HirExpression::Integer(20)),
                        Box::new(HirExpression::Integer(22)),
                    ))],
                }],
            }
        );
    }

    #[test]
    fn lowers_hir_to_mir() {
        let hir = lower_to_hir(&source());

        assert_eq!(
            lower_to_mir(&hir),
            MirProgram {
                functions: vec![MirFunction {
                    name: "main".into(),
                    registers: 3,
                    instructions: vec![
                        Instruction::Const {
                            destination: Register(0),
                            value: 20,
                        },
                        Instruction::Const {
                            destination: Register(1),
                            value: 22,
                        },
                        Instruction::Add {
                            destination: Register(2),
                            left: Register(0),
                            right: Register(1),
                        },
                        Instruction::Return(Register(2)),
                    ],
                }],
            }
        );
    }
}
