use pxp_bytecode::{Instruction, VerifyError, encode, verify};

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
