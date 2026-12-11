use pxp_core::{HeapRef, Value, ValueError};

#[test]
fn move_invalidates_the_source() {
    let mut source = Value::int(42);
    assert_eq!(source.move_value().unwrap().as_int(), Some(42));
    assert!(!source.is_valid());
    assert!(matches!(source.move_value(), Err(ValueError::Invalid)));
}

#[test]
fn heap_operations_leave_unimplemented_contract_explicit() {
    let mut value = Value::heap(HeapRef::new(1, 2));
    assert!(matches!(
        value.ensure_unique(),
        Err(ValueError::Unsupported("ensure_unique"))
    ));
    assert!(matches!(
        value.separate(),
        Err(ValueError::Unsupported("separate"))
    ));
    assert!(value.materialize().is_ok());
    assert!(value.promote().is_ok());
    value.invalidate();
    assert!(matches!(value.borrow(), Err(ValueError::Invalid)));
}
