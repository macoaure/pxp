use pxp_bytecode::{Instruction, VerifyError, encode, verify};
use pxp_vm::{VmError, execute};

fn verified(instructions: &[Instruction], register_count: u8) -> pxp_bytecode::VerifiedBytecode {
    verify(&encode(instructions), register_count).unwrap()
}

#[test]
fn adds_integers() {
    let result = execute(
        &verified(
            &[
                Instruction::LoadInt { dst: 0, value: 20 },
                Instruction::LoadInt { dst: 1, value: 22 },
                Instruction::AddInt {
                    dst: 2,
                    lhs: 0,
                    rhs: 1,
                },
                Instruction::Return { src: 2 },
            ],
            3,
        ),
        3,
    )
    .unwrap();

    assert_eq!(result.as_int(), Some(42));
}

#[test]
fn moves_a_value() {
    let result = execute(
        &verified(
            &[
                Instruction::LoadInt { dst: 0, value: 7 },
                Instruction::Move { dst: 1, src: 0 },
                Instruction::Return { src: 1 },
            ],
            2,
        ),
        2,
    )
    .unwrap();

    assert_eq!(result.as_int(), Some(7));
}

#[test]
fn verifier_rejects_invalid_register() {
    assert_eq!(
        verify(&encode(&[Instruction::LoadInt { dst: 2, value: 1 }]), 2),
        Err(VerifyError::InvalidRegister {
            word: 0,
            register: 2,
            register_count: 2,
        })
    );
}

#[test]
fn verifier_rejects_program_without_return() {
    assert!(matches!(verify(&[], 0), Err(VerifyError::MissingReturn)));
    assert!(matches!(
        verify(&encode(&[Instruction::LoadInt { dst: 0, value: 1 }]), 1),
        Err(VerifyError::MissingReturn)
    ));
}

#[test]
fn execution_preserves_frame_validation() {
    let bytecode = verified(
        &[
            Instruction::LoadInt { dst: 2, value: 1 },
            Instruction::Return { src: 2 },
        ],
        3,
    );
    assert!(matches!(
        execute(&bytecode, 2),
        Err(VmError::InvalidRegister {
            register: 2,
            register_count: 2,
        })
    ));
}

#[test]
fn rejects_integer_overflow() {
    assert!(matches!(
        execute(
            &verified(
                &[
                    Instruction::LoadInt {
                        dst: 0,
                        value: i32::MAX,
                    },
                    Instruction::LoadInt {
                        dst: 1,
                        value: i32::MAX,
                    },
                    Instruction::AddInt {
                        dst: 2,
                        lhs: 0,
                        rhs: 1,
                    },
                    Instruction::Return { src: 2 },
                ],
                3,
            ),
            3,
        ),
        Err(VmError::IntegerOverflow)
    ));
}
