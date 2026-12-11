use pxp_bytecode::{Instruction, decode, disassemble, encode, verify};
use std::panic::{AssertUnwindSafe, catch_unwind};

#[test]
fn empty_bytecode_is_stable() {
    assert_eq!(encode(&[]), Vec::<u32>::new());
    assert_eq!(decode(&[]), Ok(vec![]));
    assert_eq!(disassemble(&[]), Ok(String::new()));
    assert_eq!(verify(&[], 0), Ok(vec![]));
}

#[test]
fn encoding_decoding_and_disassembly_are_deterministic() {
    let source = vec![
        Instruction::LoadInt {
            dst: 7,
            value: i32::MIN,
        },
        Instruction::LoadInt {
            dst: 8,
            value: i32::MAX,
        },
        Instruction::AddInt {
            dst: 9,
            lhs: 7,
            rhs: 8,
        },
        Instruction::Return { src: 9 },
    ];

    let words = encode(&source);
    assert_eq!(
        words,
        vec![
            0x01_07_00_00,
            0x8000_0000,
            0x01_08_00_00,
            0x7fff_ffff,
            0x02_09_07_08,
            0x04_09_00_00,
        ]
    );
    assert_eq!(decode(&words), Ok(source));
    assert_eq!(
        disassemble(&words),
        Ok("0000: load_int r7, -2147483648\n0002: load_int r8, 2147483647\n0004: add_int r9, r7, r8\n0005: return r9\n".to_owned())
    );
}

#[test]
fn malformed_arbitrary_words_do_not_panic() {
    let words = [0, u32::MAX, 0x01_00_00_00, 0x02_ff_ff_ff, 0x80_12_34_56];

    assert!(catch_unwind(AssertUnwindSafe(|| decode(&words))).is_ok());
    assert!(catch_unwind(AssertUnwindSafe(|| disassemble(&words))).is_ok());
    assert!(catch_unwind(AssertUnwindSafe(|| verify(&words, 0))).is_ok());
}
