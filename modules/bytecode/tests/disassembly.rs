use pxp_bytecode::{Instruction, disassemble, encode};

#[test]
fn disassembly_is_readable() {
    let words = encode(&[
        Instruction::LoadInt { dst: 0, value: 7 },
        Instruction::AddInt {
            dst: 1,
            lhs: 0,
            rhs: 0,
        },
        Instruction::Return { src: 1 },
    ]);

    assert_eq!(
        disassemble(&words).unwrap(),
        "0000: load_int r0, 7\n0002: add_int r1, r0, r0\n0003: return r1\n"
    );
}
