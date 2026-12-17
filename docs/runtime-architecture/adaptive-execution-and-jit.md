## 6. Adaptive execution and compilation

### Tier 0: generic interpreter

Implement complete supported semantics, counters and portable execution. Use hot/cold path separation and efficient register access. Add profiling with bounded overhead.

### Tier 0+: adaptive interpreter

Maintain isolate-local side tables for specialization, leaving shared bytecode immutable. Add monomorphic then bounded polymorphic inline caches for arithmetic, calls, property lookup and array operations. Guard type, object layout/class version, and relevant semantic conditions. Guard failure must return to the generic path before observable effects or resume at a correctly recorded state. Use backoff for megamorphic sites; cap metadata growth. Add superinstructions only when profiles justify them.

### Tier 1: baseline JIT

Prefer Cranelift as the first backend candidate; use the same Value ABI, helpers, ownership protocol and exception convention. Implement entry/exit from compiled functions, live value/root maps, safepoints, explicit status returns or defined unwind boundaries, and reconstruction of interpreter frames. Start with whole functions or simple blocks; defer on-stack replacement until needed. Implement a hard code-cache budget, W^X executable memory, compilation quotas and retirement of compiled code only when no active or suspended frame can execute it. Cranelift is a machine-code backend, not a PHP deoptimization, GC or tiering implementation; those remain PXP responsibilities. Evaluate module-level reclamation because JITModule owns executable code memory.

### Tier 2: optimizing JIT

Build SSA with effect/alias information, explicit guards and exception edges. Order optimizations by evidence: constant folding and redundant checks; type specialization/unboxing; bounded inlining; RC elision; escape analysis and scalar replacement. Preserve overflow, coercion, reference aliasing, destructor ordering, exceptions and debug/observable state. Maintain deoptimization snapshots for every speculative exit and invalidate caches when assumptions change. Materialize eliminated values only when needed and semantically legal. Provide differential tests forcing guard failure at each deopt site.

Only compile when expected reuse and savings exceed compilation cost. Compare cold latency, steady-state throughput, total CPU and code-cache size with JIT disabled and enabled. Keep a portable no-JIT build; unsupported targets or compilation failure must fall back safely.
