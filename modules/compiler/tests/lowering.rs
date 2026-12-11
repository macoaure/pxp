use pxp_compiler::{
    HirExpression, HirFunction, HirProgram, HirStatement, Instruction, MirFunction, MirProgram,
    Register, lower_to_hir, lower_to_mir,
};
use pxp_syntax::{Expression, Function, Program, Statement};

fn source() -> Program {
    Program {
        functions: vec![Function {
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
