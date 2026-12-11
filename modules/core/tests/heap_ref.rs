use pxp_core::{HeapRef, Tag, Value};

#[test]
fn heap_refs_round_trip_at_slot_and_generation_boundaries() {
    for reference in [
        HeapRef::new(u32::MIN, u32::MIN),
        HeapRef::new(u32::MAX, u32::MIN),
        HeapRef::new(u32::MIN, u32::MAX),
        HeapRef::new(u32::MAX, u32::MAX),
    ] {
        assert_eq!(reference, Value::heap(reference).as_heap().unwrap());
        assert_eq!(Value::heap(reference).tag(), Tag::Heap);
    }
}
