use pxp_bytecode::{Instruction, decode, encode};

#[test]
fn round_trip_includes_extended_immediate() {
    let source = vec![
        Instruction::LoadInt { dst: 0, value: -42 },
        Instruction::AddInt {
            dst: 2,
            lhs: 0,
            rhs: 1,
        },
        Instruction::Move { dst: 1, src: 2 },
        Instruction::Return { src: 1 },
    ];

    assert_eq!(decode(&encode(&source)), Ok(source));
}

#[test]
fn decoder_rejects_truncated_extended_instruction() {
    assert!(decode(&[0x01_00_00_00]).is_err());
}

#[test]
fn decoder_rejects_unknown_opcode() {
    assert!(decode(&[0xff_00_00_00]).is_err());
}
