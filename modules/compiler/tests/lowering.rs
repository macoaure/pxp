use pxp_bytecode::{Instruction as BytecodeInstruction, decode};
use pxp_compiler::{
    BytecodeLoweringError, HirExpression, HirFunction, HirProgram, HirStatement, Instruction,
    MirFunction, MirProgram, Register, lower_to_bytecode, lower_to_hir, lower_to_mir,
};
use pxp_syntax::{Expression, Function, Program, Statement};

fn source() -> Program {
    Program {
        statements: vec![],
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

#[test]
fn lowers_mir_to_bytecode() {
    let mir = lower_to_mir(&lower_to_hir(&source()));

    assert_eq!(
        decode(&lower_to_bytecode(&mir.functions[0]).unwrap()).unwrap(),
        vec![
            BytecodeInstruction::LoadInt { dst: 0, value: 20 },
            BytecodeInstruction::LoadInt { dst: 1, value: 22 },
            BytecodeInstruction::AddInt {
                dst: 2,
                lhs: 0,
                rhs: 1,
            },
            BytecodeInstruction::Return { src: 2 },
        ]
    );
}

#[test]
fn rejects_values_that_do_not_fit() {
    let function = MirFunction {
        name: "main".into(),
        registers: 1,
        instructions: vec![Instruction::Const {
            destination: Register(0),
            value: i32::MAX as i64 + 1,
        }],
    };

    assert_eq!(
        lower_to_bytecode(&function),
        Err(BytecodeLoweringError::IntegerOutOfRange {
            instruction: 0,
            value: i32::MAX as i64 + 1,
        })
    );
}

#[test]
fn rejects_invalid_and_unrepresentable_registers() {
    let invalid = MirFunction {
        name: "main".into(),
        registers: 1,
        instructions: vec![Instruction::Return(Register(1))],
    };
    assert_eq!(
        lower_to_bytecode(&invalid),
        Err(BytecodeLoweringError::InvalidRegister {
            instruction: 0,
            register: Register(1),
            register_count: 1,
        })
    );

    let unrepresentable = MirFunction {
        name: "main".into(),
        registers: 300,
        instructions: vec![Instruction::Return(Register(256))],
    };
    assert_eq!(
        lower_to_bytecode(&unrepresentable),
        Err(BytecodeLoweringError::RegisterCountOutOfRange {
            register_count: 300,
        })
    );
}
