use pxp_bytecode::{Instruction, VerifyError, encode, verify};

fn verify_error(instructions: &[Instruction], register_count: u8) -> VerifyError {
    verify(&encode(instructions), register_count).unwrap_err()
}

#[test]
fn verifier_accepts_initialized_program_and_exposes_instructions() {
    let source = vec![
        Instruction::LoadInt { dst: 0, value: 7 },
        Instruction::Move { dst: 1, src: 0 },
        Instruction::AddInt {
            dst: 2,
            lhs: 0,
            rhs: 1,
        },
        Instruction::Return { src: 2 },
    ];

    let verified = verify(&encode(&source), 3).unwrap();

    assert_eq!(verified.instructions(), source.as_slice());
    assert_eq!(verified.register_count(), 3);
}

#[test]
fn verifier_rejects_empty_and_no_return_programs() {
    assert_eq!(verify_error(&[], 0), VerifyError::MissingReturn);
    assert_eq!(
        verify_error(&[Instruction::LoadInt { dst: 0, value: 1 }], 1),
        VerifyError::MissingReturn
    );
}

#[test]
fn verifier_rejects_uninitialized_reads() {
    assert_eq!(
        verify_error(&[Instruction::Return { src: 0 }], 1),
        VerifyError::UninitializedRegister {
            word: 0,
            register: 0
        }
    );
    assert_eq!(
        verify_error(
            &[
                Instruction::LoadInt { dst: 0, value: 1 },
                Instruction::AddInt {
                    dst: 1,
                    lhs: 0,
                    rhs: 2,
                },
                Instruction::Return { src: 1 }
            ],
            3,
        ),
        VerifyError::UninitializedRegister {
            word: 2,
            register: 2
        }
    );
}

#[test]
fn verifier_rejects_instructions_after_return() {
    assert_eq!(
        verify_error(
            &[
                Instruction::LoadInt { dst: 0, value: 0 },
                Instruction::Return { src: 0 },
                Instruction::LoadInt { dst: 0, value: 1 },
            ],
            1,
        ),
        VerifyError::InstructionAfterReturn { word: 3 }
    );
}

#[test]
fn verifier_rejects_invalid_register() {
    let words = encode(&[Instruction::Move { dst: 3, src: 0 }]);

    assert_eq!(
        verify(&words, 3),
        Err(VerifyError::InvalidRegister {
            word: 0,
            register: 3,
            register_count: 3,
        })
    );
}

#[test]
fn verifier_preserves_decode_errors() {
    assert_eq!(
        verify(&[0x01_00_00_00], 1),
        Err(VerifyError::Decode(pxp_bytecode::DecodeError::Truncated {
            word: 0
        }))
    );
}

#[test]
fn verifier_is_deterministic() {
    let words = encode(&[
        Instruction::LoadInt { dst: 0, value: 1 },
        Instruction::Return { src: 0 },
        Instruction::Move { dst: 0, src: 0 },
    ]);

    assert_eq!(verify(&words, 1), verify(&words, 1));
}
