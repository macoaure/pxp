use criterion::{Criterion, black_box, criterion_group, criterion_main};
use pxp_syntax::{Expression, Function, Program, Statement};

const SIZES: [(&str, usize); 3] = [("xs", 4), ("s", 16), ("m", 64)];

fn expression(size: usize, nested: bool) -> Expression {
    if nested {
        (1..size).fold(Expression::Integer(0), |left, value| {
            Expression::Add(Box::new(left), Box::new(Expression::Integer(value as i64)))
        })
    } else {
        fn right_nested(size: usize, value: i64) -> Expression {
            if size == 1 {
                Expression::Integer(value)
            } else {
                Expression::Add(
                    Box::new(Expression::Integer(value)),
                    Box::new(right_nested(size - 1, value + 1)),
                )
            }
        }

        right_nested(size, 0)
    }
}

fn program(size: usize, nested: bool) -> Program {
    Program {
        statements: vec![],
        functions: vec![Function {
            name: "main".into(),
            body: vec![Statement::Return(expression(size, nested))],
        }],
    }
}

fn benchmark_ast_construction(c: &mut Criterion) {
    let mut group = c.benchmark_group("ast construction");
    for &(label, size) in &SIZES {
        for &(shape, nested) in &[("linear", true), ("nested", false)] {
            group.bench_function(format!("{shape}/{label}"), |b| {
                b.iter(|| black_box(program(size, nested)))
            });
        }
    }
}

criterion_group!(benches, benchmark_ast_construction);
criterion_main!(benches);
