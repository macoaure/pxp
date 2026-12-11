use pxp_core::{HeapRef, Tag, Value};
use std::mem::{align_of, size_of};

#[test]
fn value_has_two_words_on_64_bit_targets() {
    assert_eq!(size_of::<Value>(), 16);
    assert_eq!(align_of::<Value>(), 8);
}

#[test]
fn scalar_tags_and_payloads_round_trip() {
    assert_eq!(Value::null().tag(), Tag::Null);
    assert_eq!(Value::bool(true).as_bool(), Some(true));
    assert_eq!(Value::int(-7).as_int(), Some(-7));
    assert_eq!(Value::float(1.5).as_float(), Some(1.5));
    assert_eq!(Value::heap(HeapRef::new(1, 2)).tag(), Tag::Heap);
}

#[test]
fn integer_read_rejects_other_value_kinds() {
    assert_eq!(Value::bool(true).as_int(), None);
    assert_eq!(Value::invalid().as_int(), None);
}
