use pxp::language::syntax::parser;
use pxp::language::syntax::syntax_tree::{parse, parse_program, Expression};

fn binary(operator: &str, left: Expression, right: Expression) -> Expression {
    Expression::Binary {
        operator: operator.to_owned(),
        left: Box::new(left),
        right: Box::new(right),
    }
}

fn unary(operator: &str, operand: Expression) -> Expression {
    Expression::Unary {
        operator: operator.to_owned(),
        operand: Box::new(operand),
    }
}

fn main() {
    rsspec::run(|ctx| {
        ctx.describe("expression parser", |ctx| {
            ctx.it("parses PHP expression and statement source roots", || {
                assert!(
                    parser::parse("<?php echo 1 + 2; $value; ?>").is_ok(),
                    "{:?}",
                    parser::parse("<?php echo 1 + 2; $value; ?>")
                );
                assert!(parser::parse("echo 1 + 2;").is_ok());
                assert!(parser::parse("<?php 1 + 2; ?>").is_ok());
                assert!(parser::parse_expression("<?php 1 + 2 ?>").is_ok());
            });

            ctx.it("rejects PXP-only declarations", || {
                for source in ["module app;", "pub fn main() {}", "let value = 1;"] {
                    assert!(parser::parse(source).is_err(), "{source}");
                }
            });

            ctx.it("parses integer and float literals", || {
                assert_eq!(parse("42"), Ok(Expression::Integer(42)));
                assert_eq!(parse("0x2a"), Ok(Expression::Integer(42)));
                assert_eq!(parse("0b101010"), Ok(Expression::Integer(42)));
                assert_eq!(parse("1_000"), Ok(Expression::Integer(1_000)));
                assert_eq!(parse("3.125"), Ok(Expression::Float(3.125)));
                assert_eq!(parse("1e3"), Ok(Expression::Float(1_000.0)));
                assert_eq!(parse(".5e2"), Ok(Expression::Float(50.0)));
            });

            ctx.it("preserves precedence and left associativity", || {
                assert_eq!(
                    parse("1 + 2 * 3 - 4"),
                    Ok(binary(
                        "-",
                        binary(
                            "+",
                            Expression::Integer(1),
                            binary("*", Expression::Integer(2), Expression::Integer(3))
                        ),
                        Expression::Integer(4),
                    ))
                );
                assert_eq!(
                    parse("8 / 4 / 2"),
                    Ok(binary(
                        "/",
                        binary("/", Expression::Integer(8), Expression::Integer(4)),
                        Expression::Integer(2)
                    ))
                );
                assert_eq!(
                    parse("1 + 2 . 3"),
                    Ok(binary(
                        ".",
                        binary("+", Expression::Integer(1), Expression::Integer(2)),
                        Expression::Integer(3)
                    ))
                );
                assert_eq!(
                    parse("\"x\" . 1 + 2"),
                    Ok(binary(
                        ".",
                        Expression::String("x".to_owned()),
                        binary("+", Expression::Integer(1), Expression::Integer(2))
                    ))
                );
            });

            ctx.it("parses nested parentheses and unary operators", || {
                assert_eq!(
                    parse("-(!(2 + 3))"),
                    Ok(unary(
                        "-",
                        unary(
                            "!",
                            binary("+", Expression::Integer(2), Expression::Integer(3))
                        )
                    ))
                );
                assert_eq!(parse("+2"), Ok(unary("+", Expression::Integer(2))));
            });

            ctx.it(
                "parses large integer literals as floating point values",
                || {
                    let magnitude = 9223372036854775808.0;
                    assert_eq!(
                        parse("9223372036854775808"),
                        Ok(Expression::Float(magnitude))
                    );
                    assert_eq!(
                        parse("-9223372036854775808"),
                        Ok(unary("-", Expression::Float(magnitude)))
                    );
                    assert_eq!(
                        parse("-0x8000000000000000"),
                        Ok(unary("-", Expression::Float(magnitude)))
                    );
                    assert!(parse("1 2").is_err());
                },
            );

            ctx.it(
                "parses the supported scalar literals",
                || {
                    assert_eq!(parse("true"), Ok(Expression::Boolean(true)));
                    assert_eq!(parse("false"), Ok(Expression::Boolean(false)));
                    assert_eq!(parse("null"), Ok(Expression::Null));
                    assert_eq!(parse("$value"), Ok(Expression::Variable("value".into())));
                    assert_eq!(parse("\"text\""), Ok(Expression::String("text".into())));
                    assert_eq!(parse("'text'"), Ok(Expression::String("text".into())));
                    assert!(matches!(parse("f(1)"), Ok(Expression::Unsupported(_))));
                    assert!(matches!(parse("name"), Ok(Expression::Unsupported(_))));
                },
            );

            ctx.it("parses nested conditional and loop statements", || {
                assert!(parse_program("$i = 0; if ($i < 2) { while ($i < 2) { $i = $i + 1; } } for (;; $i = $i + 1) { break; }").is_ok());
                assert!(parse_program("break;").is_ok());
            });
        });
    });
}
