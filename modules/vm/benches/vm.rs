use criterion::{Criterion, black_box, criterion_group, criterion_main};
use pxp_bytecode::Instruction;
use pxp_vm::execute;

fn program(instruction_count: usize) -> Vec<Instruction> {
    assert!(instruction_count >= 3);
    let mut instructions = vec![
        Instruction::LoadInt { dst: 0, value: 1 },
        Instruction::LoadInt { dst: 1, value: 0 },
    ];
    instructions.extend((2..instruction_count - 1).map(|_| Instruction::AddInt {
        dst: 0,
        lhs: 0,
        rhs: 1,
    }));
    instructions.push(Instruction::Return { src: 0 });
    instructions
}

fn bench_vm(c: &mut Criterion) {
    for count in [4, 256, 4096] {
        let instructions = program(count);
        c.bench_function(&format!("execute/{count}"), |b| {
            b.iter(|| black_box(execute(black_box(&instructions), 2)));
        });
    }
}

criterion_group!(benches, bench_vm);
criterion_main!(benches);
