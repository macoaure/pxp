//! Lowering passes between syntax, HIR and MIR.

use pxp_syntax::{Expression, Program, Statement};

use crate::{
    HirExpression, HirFunction, HirProgram, HirStatement, Instruction, MirFunction, MirProgram,
    Register,
};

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
    }
}

fn lower_expression_to_hir(expression: &Expression) -> HirExpression {
    match expression {
        Expression::Integer(value) => HirExpression::Integer(*value),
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
