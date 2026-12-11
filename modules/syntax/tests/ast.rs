use pxp_syntax::{Expression, Function, Program, Statement};

#[test]
fn builds_a_function_returning_a_sum() {
    let program = Program {
        statements: vec![],
        functions: vec![Function {
            name: "main".into(),
            body: vec![Statement::Return(Expression::Add(
                Box::new(Expression::Integer(1)),
                Box::new(Expression::Integer(2)),
            ))],
        }],
    };

    assert_eq!(program.functions[0].name, "main");
}

#[test]
fn represents_top_level_echo() {
    let program = Program {
        statements: vec![Statement::Echo(Expression::String("hello\nworld".into()))],
        functions: vec![],
    };

    assert_eq!(
        program.statements[0],
        Statement::Echo(Expression::String("hello\nworld".into()))
    );
}
