use criterion::{Criterion, black_box, criterion_group, criterion_main};
use pxp_bytecode::{Instruction, VerifiedBytecode, encode, verify};
use pxp_vm::execute;

fn program(instruction_count: usize, repeated: Instruction) -> VerifiedBytecode {
    assert!(instruction_count >= 3);
    let mut instructions = vec![
        Instruction::LoadInt { dst: 0, value: 1 },
        Instruction::LoadInt { dst: 1, value: 0 },
    ];
    instructions.extend((0..instruction_count - 3).map(|_| repeated.clone()));
    instructions.push(Instruction::Return { src: 0 });
    verify(&encode(&instructions), 2).unwrap()
}

fn bench_vm(c: &mut Criterion) {
    for (workload, repeated) in [
        (
            "add_int",
            Instruction::AddInt {
                dst: 0,
                lhs: 0,
                rhs: 1,
            },
        ),
        ("move", Instruction::Move { dst: 0, src: 0 }),
        ("load_int", Instruction::LoadInt { dst: 0, value: 1 }),
    ] {
        for count in [4, 256, 4096] {
            let bytecode = program(count, repeated.clone());
            c.bench_function(&format!("execute/{workload}/{count}"), |b| {
                b.iter(|| black_box(execute(black_box(&bytecode), 2)));
            });
        }
    }
}

criterion_group!(benches, bench_vm);
criterion_main!(benches);
