use pxp_bytecode::Instruction;
use pxp_vm::{VmError, execute};

#[test]
fn adds_integers() {
    let result = execute(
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
    )
    .unwrap();

    assert_eq!(result.as_int(), Some(42));
}

#[test]
fn moves_a_value() {
    let result = execute(
        &[
            Instruction::LoadInt { dst: 0, value: 7 },
            Instruction::Move { dst: 1, src: 0 },
            Instruction::Return { src: 1 },
        ],
        2,
    )
    .unwrap();

    assert_eq!(result.as_int(), Some(7));
}

#[test]
fn rejects_invalid_register() {
    assert!(matches!(
        execute(&[Instruction::LoadInt { dst: 2, value: 1 }], 2),
        Err(VmError::InvalidRegister {
            register: 2,
            register_count: 2,
        })
    ));
}

#[test]
fn rejects_program_without_return() {
    assert!(matches!(execute(&[], 0), Err(VmError::MissingReturn)));
    assert!(matches!(
        execute(&[Instruction::LoadInt { dst: 0, value: 1 }], 1),
        Err(VmError::MissingReturn)
    ));
}

#[test]
fn rejects_integer_overflow() {
    assert!(matches!(
        execute(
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
        Err(VmError::IntegerOverflow)
    ));
}
