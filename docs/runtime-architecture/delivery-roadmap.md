## 9. Delivery roadmap — vertical slices

| Phase | Implementation | Exit gate |
| --- | --- | --- |
| 0 — Baseline | Pin PHP, architecture decisions, PHPT/differential harness, benchmark scripts | Reproducible baseline and supported-feature matrix |
| 1 — Executable nucleus | Parser subset -> HIR -> bytecode -> verified interpreter; scalar Value, frames, arithmetic, branches, function calls, basic budget | End-to-end scalar programs match PHP; measured cold startup |
| 2 — Heap and ownership | Stable heap, strings, general/packed arrays, COW, ref cells, fallible paths, exceptions and cleanup | Differential aliasing tests, failure injection, no ownership invariant violations |
| 3 — Objects and lifetimes | Objects, closures, properties, resources, destructor state machine, cycle collection, weak refs/WeakMap as supported | Cyclic, resurrection, reentrancy and shutdown tests; memory stabilizes on repeat workloads |
| 4 — Persistent execution | Isolates, request state, fibers as supported, immutable code cache, resource limits | No cross-isolate mutable references; roots across suspended frames; long-run tests |
| 5 — Interpreter optimization | Profiling, compact encoding experiments, inline caches, specialization and selected superinstructions | Generic/adaptive differential parity; measured gain on representative workloads |
| 6 — Memory optimization | Backend comparison, layout experiments, selective arenas/slabs, packed typed arrays | Measured CPU/RSS benefit; no regressions in ownership, limits or shutdown |
| 7 — Baseline JIT | Cranelift, code budget, fallback, safepoints and frame reconstruction | Interpreter/JIT parity, forced exits, executable memory audit |
| 8 — Optimizing JIT | SSA, unboxing, RC elision, inlining, escape analysis | Deopt and aliasing parity; justified end-to-end improvements |
| 9 — Optional advanced work | Incremental GC, broader platform/SAPI/extension coverage, native cache | Independent design and workload-based go/no-go |

Run instrumentation, correctness tests and benchmarks from Phase 1 onward. FFI contract and cache format decisions begin early; implementations expand as the runtime becomes stable. A phase may be split or reordered based on measured dependencies, but no optimizer bypasses its semantic prerequisites.
