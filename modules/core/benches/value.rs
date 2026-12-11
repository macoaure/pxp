use criterion::{BatchSize, Criterion, black_box, criterion_group, criterion_main};
use pxp_core::{HeapRef, Tag, Value};
use std::mem::{align_of, size_of};

fn value_construction(c: &mut Criterion) {
    c.bench_function("value_int_construction", |b| {
        b.iter(|| black_box(Value::int(black_box(42))))
    });
    c.bench_function("value_float_construction", |b| {
        b.iter(|| black_box(Value::float(black_box(42.0))))
    });
}

fn value_tag(c: &mut Criterion) {
    c.bench_function("value_tag_inspection", |b| {
        b.iter(|| black_box(black_box(Value::int(42)).tag() == Tag::Int))
    });
    c.bench_function("value_int_read", |b| {
        b.iter(|| black_box(black_box(Value::int(42)).as_int()))
    });
}

fn value_ownership(c: &mut Criterion) {
    c.bench_function("value_move", |b| {
        b.iter_batched(
            || Value::int(42),
            |mut value| black_box(value.move_value().unwrap()),
            BatchSize::SmallInput,
        )
    });
    c.bench_function("value_retain", |b| {
        b.iter(|| black_box(black_box(Value::int(42)).retain().unwrap()))
    });
    c.bench_function("value_release", |b| {
        b.iter_batched(
            || Value::int(42),
            |mut value| {
                value.release();
                black_box(value)
            },
            BatchSize::SmallInput,
        )
    });
}

fn heap_ref_construction(c: &mut Criterion) {
    c.bench_function("heap_ref_construction", |b| {
        b.iter(|| black_box(HeapRef::new(black_box(42), black_box(7))))
    });
}

fn value_layout(c: &mut Criterion) {
    c.bench_function("value_layout", |b| {
        b.iter(|| {
            let layout = (size_of::<Value>(), align_of::<Value>());
            black_box(layout);
            assert_eq!(layout, (16, 8));
        })
    });
}

criterion_group!(
    benches,
    value_construction,
    value_tag,
    value_ownership,
    heap_ref_construction,
    value_layout,
);
criterion_main!(benches);
