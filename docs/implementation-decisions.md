# PXP implementation decisions

Status: reference for the implementation at commit `9998459`.

This document records why the current architecture and measured optimizations
look the way they do. It is written for contributors and reviewers. “Current”
means present in source or supported by checked-in project documentation; a
design described in a plan is not treated as implemented.

## Status vocabulary

| Label | Meaning |
|---|---|
| **Implemented** | Present in production source and covered by the current contract/tests. |
| **Experimental** | Implemented or measured for the current slice, but not a compatibility or release claim. |
| **Planned** | Named as follow-up work in current project documentation, not present in the shipped path. |
| **Rejected for now** | Considered and intentionally excluded from this milestone; may be revisited with evidence. |

## Decision table

| Decision | Status | Rationale | Evidence | Consequences |
|---|---|---|---|---|
| Split the runtime into `syntax`, `compiler`, `core`, `bytecode`, and `vm` crates | **Implemented** | Keep syntax, lowering, value representation, executable format, and execution contracts independently testable | Workspace members in `Cargo.toml`; crate modules and tests; `docs/implementation-report.md` | More explicit interfaces and crate wiring; changes crossing a boundary need deliberate API updates |
| Use AST → HIR → MIR → register bytecode → verifier → VM | **Implemented** | Preserve semantic/lowering stages before execution and make the verifier a VM precondition | `modules/compiler/src/{hir.rs,mir.rs,lowering.rs}`; `modules/bytecode/src/verify.rs`; `modules/vm/src/lib.rs`; `docs/semantic-contract.md` | The current language and bytecode slice are small; later passes must extend each stage and its tests |
| Keep the VM register-based | **Implemented** | The MIR already has virtual registers and the bytecode instructions address registers directly | `modules/compiler/src/mir.rs`; `modules/bytecode/src/instruction.rs`; VM benchmarks | Frame size and register validity are explicit; the format is not yet a full PHP opcode set |
| Retain the verified register count in `VerifiedBytecode` | **Implemented** | The VM must allocate the exact frame validated by the verifier, without a second caller-supplied count or repeated structural checks | `VerifiedBytecode::register_count`; commit `24a93e4`; `docs/semantic-contract.md` | `execute` accepts one trusted contract; malformed bytecode must be rejected before execution |
| Use a fixed `#[repr(C)]` two-word `Value` | **Implemented** | Stable, simple scalar/heap-tag representation is easier to inspect and benchmark than a layout inferred from a Rust enum | `modules/core/src/value.rs`; `Tag`; `modules/core/tests/value.rs` | Current target contract is 16 bytes and 8-byte alignment; payload/tag semantics remain explicit |
| Make `HeapRef` an opaque slot/generation identity | **Experimental** | Reserve a heap-facing value representation without inventing a heap, pointer provenance policy, or collector in the scalar milestone | `modules/core/src/heap_ref.rs`; boundary tests; `core/docs/implementation-plan.md` | Heap values can round-trip as identities only; no dereference, validation, allocation, or destruction exists |
| Expose explicit ownership operations | **Experimental** | PHP-like aliases and future managed values need visible movement and lifetime boundaries | `modules/core/src/ownership.rs`; `modules/core/tests/ownership.rs` | `move_value`, `retain`, `release`, `borrow`, and `replace` have current slot semantics; heap-dependent operations return `Unsupported` |
| Distinguish `retain`, `borrow`, and scalar read | **Implemented** | Acquiring an owner, borrowing a slot, and reading an inline integer are different costs and effects | `Value::retain`, `Value::borrow`, `Value::as_int`; VM `retain`/`read_int` helpers | `Move`/`Return` retain; `AddInt` reads; changing this distinction changes lifetime and benchmark meaning |
| Read inline integers directly in `AddInt` | **Experimental** | Avoid temporary `Value` ownership copies on a hot scalar path while preserving invalid-value and type checks | commits `f31f848`, `9998459`; `read_int`; `as_int` fast tag-mask path; VM tests and core benchmark | Applies only to inline integers; it does not establish a general optimization rule for heap values |
| Use Criterion controls for VM evidence | **Experimental** | Separate approximate dispatch/load/add costs and keep encoding/verification out of execute timing | `modules/vm/benches/vm.rs`; `docs/benchmark-methodology.md`; `docs/performance-audit.md` | Results are baselines and review evidence, not universal performance claims |
| Defer a real heap, GC, and JIT | **Planned / Rejected for now** | The executable scalar contract must become correct and measurable before adding ownership graphs, roots, barriers, deoptimization, or code generation | `docs/implementation-report.md`; `docs/semantic-contract.md`; `core/docs/implementation-plan.md` | Strings, arrays, objects, cycles, and adaptive/JIT execution remain unsupported |
| Do not adopt NaN boxing or tagged pointers as the current layout | **Rejected for now** | The current 16-byte contract is already testable; denser representations would add layout and portability risk before representative benchmarks exist | `core/docs/implementation-plan.md`; layout test | Revisit only with a measured workload and a complete value/ownership contract |
| Keep unsafe out of the current scalar path | **Rejected for now** | Safe Rust is sufficient for the current values, verifier, and interpreter; direct pointers would require a real heap and stronger lifetime/provenance rules | No `unsafe` in current runtime crates; `core/docs/implementation-plan.md` | Future allocator/heap/FFI/JIT work may require tightly contained unsafe code and new invariants |

## Architecture and execution pipeline

The workspace is five subject-focused crates:

```text
pxp-syntax   →   pxp-compiler   →   pxp-bytecode   →   pxp-vm
                    ↓                  ↑              ↓
                 HIR/MIR        verify → VerifiedBytecode   pxp-core::Value
```

`pxp-syntax` defines the current AST (`Program`, `Function`, `Statement`, and
`Expression`). The implemented expression subset is integer literals and
addition, with return statements. `pxp-compiler` lowers AST to HIR, HIR to
linear MIR, and MIR to encoded bytecode. Lowering rejects a register count that
does not fit in `u8`, invalid register references, and integers outside the
bytecode `i32` representation (`modules/compiler/src/lowering.rs`).

`pxp-bytecode` is value-independent. Its current instructions are `LoadInt`,
`AddInt`, `Move`, and `Return`; codec and disassembly are separate from
verification. `verify` decodes the words, checks register bounds, tracks
initialization, rejects instructions after `Return`, and requires a return. It
returns `VerifiedBytecode`, which owns the checked instruction vector and the
checked `u8` register count.

`pxp-vm::execute` accepts only `VerifiedBytecode`, allocates a frame with that
count, initializes every slot to `Value::invalid()`, and executes without
repeating verifier checks. `LoadInt` writes an inline integer. `AddInt` reads
two initialized integers and uses checked `i32` addition. `Move` and `Return`
call the ownership-preserving `retain` helper. The vertical test proves the
implemented path with `20 + 22 → Value::Int(42)`.

### Register-count invariant

For every instruction consumed by the VM:

```text
instruction register < VerifiedBytecode::register_count()
```

The verifier establishes this invariant for all operands before constructing
`VerifiedBytecode`; the VM allocates exactly that many slots and receives no
independent count. The compiler establishes the same bound while lowering MIR,
and verifier tests cover invalid registers. This is why deleting per-instruction
VM bounds checks is safe only while the VM input remains `VerifiedBytecode`.

Initialization is a separate invariant: every source register of `AddInt`,
`Move`, and `Return` must have been initialized by an earlier instruction. The
verifier tracks this structurally; runtime value checks remain where the
operation needs a particular value kind.

## Value representation and ownership

`Value` is `#[repr(C)]` with two `u64` fields:

```text
type_and_flags: u64   // low byte is the Tag
payload:        u64
```

The current tags are `Null`, `Bool`, `Int`, `Float`, `Heap`, and `Invalid`.
Null, booleans, signed integers, and IEEE-754 doubles use the payload inline.
`Heap` stores the opaque `HeapRef` payload. `Invalid` marks an uninitialized or
released slot. `modules/core/tests/value.rs` asserts size 16 and alignment 8,
and round-trip tests cover the scalar tags and heap identity boundaries.

The ownership API is intentionally more explicit than the current storage
implementation:

| Operation | Current meaning |
|---|---|
| `move_value` | Transfer the slot value and invalidate the source. |
| `retain` | Copy the logical value as another owner; no real heap is touched yet. |
| `release` / `invalidate` | Invalidate this slot; no external resource is released by the placeholder. |
| `borrow` | Return a reference to a valid slot without acquiring ownership. |
| `replace` | Install a valid replacement and return the previous value. |
| `ensure_unique` / `separate` | Return `Unsupported` for heap values because no heap policy exists; scalars can use the placeholder behavior. |
| `materialize` / `promote` | Validate the slot; they do not allocate or move storage yet. |

This distinction matters in the VM. `Move` and `Return` need an owned result,
so they retain. `AddInt` needs only two scalar reads, so it checks validity and
calls `Value::as_int` without manufacturing temporary owners. `as_int` itself
checks the tag byte directly, which is the change in `9998459`; its contract is
still “inline integer read, no coercion, no ownership acquisition.”

## Optimization evidence and limits

The benchmark protocol separates AST construction, compiler stages, bytecode
operations, `Value` operations, and VM execution. VM workloads are encoded and
verified before `b.iter`; each timed iteration calls `execute` on prebuilt
`VerifiedBytecode`. The VM controls are `add_int`, `move`, and `load_int` at 4,
256, and 4096 instructions. They expose fixed-cost and per-instruction trends,
but they do not isolate frame allocation from dispatch or value work.

The checked-in performance audit records one same-commit run with 20 samples:

| Workload | 4 | 256 | 4096 |
|---|---:|---:|---:|
| `add_int` | 18.9 ns | 786 ns | 12.6 µs |
| `move` | 17.7 ns | 482 ns | 7.4 µs |
| `load_int` | 18.1 ns | 344 ns | 5.1 µs |

The same audit reports WSL2 variance and an earlier experiment where removing
temporary `Value` copies performed worse (about 27.8 µs versus about 20.9 µs at
4096 instructions). The conclusion is deliberately limited: the current
numbers are a fresh investigation baseline, and the direct integer-read change
is supported by the path-specific tests and benchmark shape, not by a stable
cross-host causal claim. Future comparisons must record revision, environment,
workload, Criterion output, and confidence intervals; a reproducible 5%+
representative regression is the documented block threshold.

## Compatibility boundary

This is an experimental scalar execution contract, not PHP compatibility. The
current bytecode uses `i32` operands and rejects integer overflow. The current
path has no parser/lexer for PHP, strings, arrays, objects, references,
warnings/notices, PHP exception behavior, or Zend extension ABI. `HeapRef` does
not make heap values executable. No implementation claim should imply complete
PHP semantics.

## Invariants and acceptance criteria

Changes to the pipeline are acceptable only when they preserve or explicitly
update these contracts:

1. Every executable bytecode input has passed `verify` and carries its checked
   register count.
2. Every register operand is within the frame, and every read source is
   initialized before execution.
3. Every new instruction specifies its read registers, initialized registers,
   terminal behavior, possible errors, verifier rule, VM behavior, and an
   end-to-end test (`docs/semantic-contract.md`).
4. `Value` layout, tag meanings, invalid-slot behavior, and ownership effects
   remain tested when changed.
5. Performance claims use the documented Criterion protocol and are not based
   on `cargo test` elapsed time or one uncontrolled fastest sample.
6. The correctness gate remains `cargo test --workspace`, `cargo fmt --all
   -- --check`, and `cargo clippy --workspace --all-targets -- -D warnings`.

## Next decisions

The next work should first close scalar semantic gaps and refresh reproducible
benchmarks after the verified-bytecode and integer-read changes. Then decide,
with tests and measurements, the ownership/heap contract: typed storage,
generation validation, destruction, aliases, COW, and roots. Only after that
should the project decide whether a collector, adaptive specialization, or a
JIT earns a place in the execution path. A new value representation (including
NaN boxing or direct pointers) needs a representative benchmark and an updated
layout/ownership contract before adoption.

## Source map

Primary implementation sources: `Cargo.toml`; `modules/syntax/src/`;
`modules/compiler/src/`; `modules/bytecode/src/`; `modules/core/src/`;
`modules/vm/src/`. Contract and evidence sources: `docs/semantic-contract.md`,
`docs/benchmark-methodology.md`, `docs/performance-audit.md`,
`docs/verified-bytecode-baseline.md`, `docs/implementation-report.md`, and
`modules/core/docs/implementation-plan.md`.
