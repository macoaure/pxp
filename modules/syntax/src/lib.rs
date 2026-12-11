//! Abstract syntax tree for the small PXP language pipeline.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Program {
    pub functions: Vec<Function>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Function {
    pub name: String,
    pub body: Vec<Statement>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Statement {
    Return(Expression),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Expression {
    Integer(i64),
    Add(Box<Expression>, Box<Expression>),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_a_function_returning_a_sum() {
        let program = Program {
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
}
