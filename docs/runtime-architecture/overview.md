# PXP — Runtime Architecture and Implementation Plan v2

Status: proposed target architecture; the current implementation is a partial prototype and performance claims have not been validated. This revision assumes PXP is an independent Rust implementation of PHP, not a php-src patch. The target is faster execution and lower memory/CPU use without changing the observable semantics of the supported PHP subset.

## Current implementation snapshot

The architecture below is the target, not a claim that those layers already exist. The current state is split into working behavior, foundations that are not connected to language values, and work still required.

### Implemented and working

- The `pxp --eval '<expression>'` path parses a numeric expression, compiles it to register bytecode, verifies register use, and interprets arithmetic. See `engine/language/execution/`.
- The Pest grammar is split into `engine/language/syntax/grammar/`. It accepts the documented scalar expression and statement subset. `syntax_tree::parse_program` builds expression and control-flow nodes; the engine compiles statements to jump-based bytecode and `pxp --run <file>` executes them.
- `Value` represents inline `Null`, `Boolean`, `Integer`, `Float`, and `String` values. Variables live in a per-program execution map; references, arrays, and objects are not implemented.
- `MemoryBudget` tracks live and peak requested bytes by domain. The numeric expression path charges bytecode, verifier state, and VM register storage. The program path charges statement instruction storage; parser allocations, embedded expressions, variables, and output are not fully accounted. The default execution limit is 16 MiB and both APIs expose a per-call limit.
- Tests cover numeric and scalar program execution, grammar/AST behavior, and memory primitives. There is no PHP differential suite or pinned PHP build/configuration yet; PHP 8.5 is currently a syntax reference only.

### Memory foundations implemented, but not connected to language values

- `Heap<T>` provides stable, isolate-checked generational handles, explicit retain/release, weak handles, edge storage, bounded candidate buffering, iterative trial-deletion collection, and budgeted heap/worklist allocations.
- `RootStack` provides explicit roots and cleanup. Finalizable nodes can be returned as work handles; the heap defers reclamation until the executor completes that work and then rechecks reachability for resurrection.
- This is a generic heap API. The runtime does not define heap-backed strings, arrays, objects, reference cells, closures, or resources; it does not provide per-type `trace_edges`; and the interpreter does not use the heap. Finalizer work is not yet dispatched to user destructors.

### Memory management completion plan

“Complete” means memory ownership is part of normal language execution: every runtime allocation has a defined owner and budget, every live value is rooted, unreachable cycles are reclaimed safely, and PHP-visible destruction semantics match the selected compatibility version. The heap and budget primitives alone do not meet this bar. Details and design constraints are in [Memory management](memory-management.md) and [Value representation and ownership](values-and-ownership.md).

1. **Choose the memory compatibility contract.** Pin the PHP version and document which memory-limit, reference, weak-reference, destructor, shutdown, and fiber behaviors PXP supports. Separate the PHP-compatible limit from any stricter host/isolate budget. **Done when:** the behavior matrix and failure categories are agreed and can be used as test expectations.
2. **Define owning runtime values.** Extend numeric-only `Value` with heap-backed values and explicit retain, release, move, borrow, replacement, and tracing rules. Add heap payloads for strings, ordered arrays, reference cells, objects, closures, and resources in the order required by the supported language subset. Preserve array copy-on-write and object/reference identity. **Done when:** copying, moving, mutation, and error unwinding preserve ownership and aliasing invariants for each implemented type.
3. **Account for all runtime-owned storage.** Route payload growth, arrays/strings, VM frames, compiler/parser scratch, bytecode, GC worklists, and native resources through fallible reservations and checked size arithmetic. Keep allocator-reported/process memory distinct from requested-byte accounting. **Done when:** allocation and growth either reserve budget before mutation or fail without leaking reservations or corrupting values; all owned runtime domains are reported.
4. **Root values at execution boundaries.** Replace/manualize frame ownership with root scopes for active and suspended frames, globals, tasks/fibers, exceptions, native handles, and temporary values at safepoints. Ensure return, unwind, cancellation, and shutdown release roots exactly once. **Done when:** every path that can collect or reenter user code has an auditable root set, and frame cleanup is verified on normal and exceptional exits.
5. **Trace and collect cycles.** Implement `trace_edges` for every collectable runtime type, weak-reference semantics for the selected PHP version, and safe write/edge updates. Keep collection iterative and bounded; collect at defined runtime safepoints and expose candidate overflow/fallback behavior. **Done when:** tests demonstrate reclamation of unreachable cycles while rooted graphs survive, including aliases, weak references, and collection under candidate-buffer overflow.
6. **Dispatch finalizers through the executor.** Consume heap finalizer work without holding mutable heap borrows across user code. Specify nested collection, exceptions, reentrancy, resurrection, repeated destruction, new allocations, and shutdown behavior; retain and recheck objects until finalization completes. **Done when:** each destructor runs at most once, resurrection preserves object identity and reachability, and failures leave the heap in a valid recoverable state.
7. **Integrate budgets and isolate lifecycle.** Create and tear down request/isolate state with explicit cleanup order; handle memory-limit errors versus host allocation failure; add bounded emergency cleanup/diagnostic capacity and allocation-failure injection. Add resource accounting and GC/memory statistics, including collection and destructor time. **Done when:** failure injection across allocation, growth, collection, finalization, unwind, and teardown leaves no dangling roots or accounting imbalance, and reported counters return to baseline after cleanup.
8. **Validate compatibility and limits.** Add focused ownership/GC tests plus PHPT or differential cases for the pinned PHP behaviors and memory-limit boundaries. Document that RSS/PSS and allocator retention may differ from requested live-byte totals. **Done when:** required cases pass consistently and the runtime reports its supported limits without claiming total process-memory enforcement.

The steps are ordered by dependency: value ownership and accounting precede interpreter roots; roots and tracing precede cycle collection; executor finalization and lifecycle handling precede compatibility claims. Profiling and alternative allocator work are performance investigations after this correctness path is in place.

### Other work required to complete the target architecture

1. **Lock the compatibility boundary:** choose and pin a PHP version/build and supported syntax matrix; add reproducible PHPT/differential testing.
2. **Complete the front end:** implement the supported PHP/PXP grammar and diagnostics, AST construction for all supported forms, HIR, and whole-program statements, functions, variables, and control flow.
3. **Build remaining runtime layers:** standard library and CLI/SAPI behavior, persistent isolates, immutable code cache, and the versioned FFI contract.
4. **Add optional performance tiers:** profiling, adaptive interpretation, then JIT work only after interpreter parity and benchmark gates are established.

For memory-specific detail, including which accounting and lifecycle requirements remain open, see [Memory management](memory-management.md). The current executable slice and its exclusions are also listed in [First milestone and exclusions](first-milestone.md).

## 1. Scope and architectural constraints

- Pin a PHP reference version and exact php-src commit in a reproducible manifest; the choice of version remains open. Record platform, compiler, SAPI, extensions, OPcache/JIT options and workload. Initially target Linux x86-64; add AArch64 after portable interpreter tests. These are proposed scope decisions, not existing PXP requirements.
- Separate language compatibility, standard library compatibility, SAPI compatibility and Zend extension ABI compatibility. Prioritize the first two; define a new versioned native extension API. Do not claim Zend ABI compatibility through opaque handles: existing extensions can depend on Zend layouts, macros and lifecycle rules.
- Implement the runtime in Rust stable, pin the toolchain, and isolate unsafe code behind documented, audited APIs. Unsafe is permitted only when necessary for representation, storage, FFI or executable code. Do not assume Rust eliminates semantic bugs, memory leaks or OOM termination.
- One mutator thread per isolate initially; multiple fibers may share that isolate. Do not allow mutable PHP values to cross isolates implicitly. Immutable code/metadata may be shared; communication copies or serializes values. Native code is trusted; isolates are not a security sandbox.

## 2. Target runtime architecture

The diagram is the intended end state. The current code includes a numeric expression register VM, a statement bytecode interpreter for the Phase 1 subset, and separate memory primitives. Expressions inside statement bytecode are still evaluated from AST nodes rather than lowered into register instructions.

```text
PHP source -> parser / AST -> semantic lowering / HIR -> register bytecode
                                      |                       |
                                      |                  verifier / loader
                                      |                       |
                                      +---------------> immutable code cache
                                                              |
                                         generic interpreter (Tier 0)
                                                              |
                                         adaptive interpreter (Tier 0+)
                                                              |
                                             baseline JIT (Tier 1)
                                                              |
                                      optimizing SSA + Cranelift (Tier 2)
                                                              |
                          shared runtime semantics / helpers / execution context
                                                              |
                         Value + ownership + collections + objects + resources
                                                              |
                             non-moving heap / RC / cycle collector / budgets
                                                              |
                                     allocator backend / OS virtual memory
```

The portable interpreter is the semantic oracle within PXP. All execution tiers call the same semantic primitives or implement verified equivalent fast paths. Compiled code must be optional, disposable and reproducible; enabling JIT must not be a requirement to execute any supported program.
