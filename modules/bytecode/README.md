# pxp-bytecode

Minimal register bytecode for the PXP execution pipeline. The crate is
independent of runtime values and does not execute instructions.

Each instruction starts with one 32-bit word in native `u32` form:

```text
31..24 opcode | 23..16 operand A | 15..8 operand B | 7..0 operand C
```

`LoadInt` uses the next word as a signed 32-bit immediate. The current opcodes
are `LoadInt`, `AddInt`, `Move`, and `Return`.

Call `verify` before execution. It returns an opaque `VerifiedBytecode` whose
instructions have valid registers, initialized reads, and no instructions
after `Return`. `LoadInt` initializes its destination; `AddInt` and `Move`
require initialized sources and initialize their destinations; `Return`
requires an initialized source. Empty programs and programs without `Return`
are rejected. Decode errors and invalid-register errors are preserved.

This crate is intentionally not part of the root Cargo workspace yet. Run its
checks with `cargo test --manifest-path modules/bytecode/Cargo.toml`.
