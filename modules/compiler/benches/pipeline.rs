use criterion::{Criterion, black_box, criterion_group, criterion_main};
use pxp_compiler::{lower_to_bytecode, lower_to_hir, lower_to_mir};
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

fn benchmark_pipeline(c: &mut Criterion) {
    let mut group = c.benchmark_group("compiler pipeline");
    for &(label, size) in &SIZES {
        for &(shape, nested) in &[("linear", true), ("nested", false)] {
            let ast = program(size, nested);
            let hir = lower_to_hir(&ast);
            let mir = lower_to_mir(&hir);

            group.bench_function(format!("ast-to-hir/{shape}/{label}"), |b| {
                b.iter(|| black_box(lower_to_hir(black_box(&ast))))
            });
            group.bench_function(format!("hir-to-mir/{shape}/{label}"), |b| {
                b.iter(|| black_box(lower_to_mir(black_box(&hir))))
            });
            group.bench_function(format!("mir-to-bytecode/{shape}/{label}"), |b| {
                b.iter(|| black_box(lower_to_bytecode(black_box(&mir.functions[0]))))
            });
        }
    }
}

criterion_group!(benches, benchmark_pipeline);
criterion_main!(benches);
