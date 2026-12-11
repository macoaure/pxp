# VerifiedBytecode baseline audit

## Finding

The current VM benchmark needs a fresh baseline after `execute` changed to
accept `VerifiedBytecode`. The old `abc9297` reference predates that API and
does not measure the same input type.

The timed path combines fresh frame allocation, instruction dispatch, `Value`
operations, and return. Encoding and verification remain outside `b.iter`.
The current suite can show fixed-cost versus per-instruction changes, but
cannot attribute a change to frame allocation, dispatch, or `Value` work alone.

## Fresh baseline protocol

Run from a clean checkout and record the environment required by
`docs/benchmark-methodology.md`:

```sh
PXP_REV=$(git rev-parse HEAD)
date --iso-8601=seconds
printf 'revision: %s\n' "$PXP_REV"
git status --porcelain=v1
rustc -Vv
cargo -V
rustup show active-toolchain
uname -a
lscpu
```

Then run the correctness gates and save a baseline using the immutable revision:

```sh
cargo test --workspace --locked
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo bench -p pxp-bytecode --bench bytecode -- --save-baseline "verified-bytecode-$PXP_REV"
cargo bench -p pxp-core --bench value -- --save-baseline "verified-bytecode-$PXP_REV"
cargo bench -p pxp-vm --bench vm -- --save-baseline "verified-bytecode-$PXP_REV"
```

Do not compare these measurements with an old run that used decoded
`Instruction` slices. Preserve `target/criterion/`, commands, and environment
with the result record.

## Attribution rule

The `add_int`, `move`, and `load_int` series are controls, not proof of a
specific bottleneck. A component-level claim requires the targeted series to
move as predicted without a contradictory regression in the other series.
Otherwise report only the combined VM result and mark the cause unproven.

Use the existing gates: a reproducible regression of at least 5% in a
representative case blocks; overlapping intervals or host-dependent direction
remain review-only.
