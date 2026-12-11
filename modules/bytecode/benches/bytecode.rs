use criterion::{Criterion, black_box, criterion_group, criterion_main};
use pxp_bytecode::{Instruction, decode, disassemble, encode, verify};

fn instructions(count: usize) -> Vec<Instruction> {
    assert!(count >= 3);
    let mut instructions = vec![Instruction::LoadInt { dst: 0, value: 1 }];
    instructions.extend((1..count - 1).map(|_| Instruction::AddInt {
        dst: 0,
        lhs: 0,
        rhs: 0,
    }));
    instructions.push(Instruction::Return { src: 0 });
    instructions
}

fn bench_bytecode(c: &mut Criterion) {
    for count in [4, 256, 4096] {
        let instructions = instructions(count);
        let words = encode(&instructions);

        c.bench_function(&format!("encode/{count}"), |b| {
            b.iter(|| black_box(encode(black_box(&instructions))));
        });
        c.bench_function(&format!("decode/{count}"), |b| {
            b.iter(|| black_box(decode(black_box(&words))));
        });
        c.bench_function(&format!("verify/{count}"), |b| {
            b.iter(|| black_box(verify(black_box(&words), 1)));
        });
        c.bench_function(&format!("disassemble/{count}"), |b| {
            b.iter(|| black_box(disassemble(black_box(&words))));
        });
    }
}

criterion_group!(benches, bench_bytecode);
criterion_main!(benches);
