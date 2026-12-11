use pxp_bytecode::verify;
use pxp_compiler::{lower_to_bytecode, lower_to_hir, lower_to_mir};
use pxp_syntax::{Expression, Function, Program, Statement};
use pxp_vm::execute;

#[test]
fn compiles_and_executes_a_sum() {
    let program = Program {
        statements: vec![],
        functions: vec![Function {
            name: "main".into(),
            body: vec![Statement::Return(Expression::Add(
                Box::new(Expression::Integer(20)),
                Box::new(Expression::Integer(22)),
            ))],
        }],
    };
    let hir = lower_to_hir(&program);
    let mir = lower_to_mir(&hir);
    let words = lower_to_bytecode(&mir.functions[0]).unwrap();
    let bytecode = verify(&words, 3).unwrap();

    assert_eq!(execute(&bytecode).unwrap().as_int(), Some(42));
}
