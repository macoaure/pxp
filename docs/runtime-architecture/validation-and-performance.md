## 10. Validation and performance gates

Build a supported-feature PHPT manifest with pass/fail/unsupported, reason and PHP version. No silently skipped failures. Compare stdout/stderr, error kinds and timing/order where observable, return values, exit codes, destructor side effects and reference identity. Normalize only documented nondeterminism. Generate small programs for differential fuzzing of aliases, coercions, array keys, calls, GC and exceptions; persist minimized regressions. Test interpreter vs adaptive vs each JIT tier, including forced deopt and forced collection. Use Miri for compatible Rust components, ASan/UBSan for applicable native/unsafe code, and fuzzing for parsing, bytecode and FFI. Miri is not a native JIT verifier; use machine-code execution tests and architecture-specific audits.

Measure workloads separately: startup and short CLI scripts; scalar loops; strings and JSON; dense/mixed arrays; objects/closures/references; cyclic graphs; allocation churn; persistent worker loops; and supported real PHP libraries/apps. Do not benchmark Laravel/Symfony/Magento as compatible until the required language and library features actually run. Compare exact reference PHP revision with appropriate OPcache/JIT on/off configurations; record compiler flags, hardware, OS, CPU affinity, warmup, repetitions and uncertainty. Avoid comparing PXP with an interpreter-only PHP baseline if claiming superiority to PHP with JIT.

| Dimension | Measurement |
| --- | --- |
| Execution | wall time, process CPU time, throughput, p50/p95/p99 latency |
| Memory | peak/steady RSS, PSS for shared processes, live heap, reserved/committed memory |
| Allocation | counts/bytes, per-class churn, retained memory, allocation failures |
| GC | candidate counts, visited edges, reclaimed bytes, traversal/finalizer pauses |
| Hardware | instructions retired, cycles, cache and branch misses where available |
| Compiler | compile time, code size, code-cache bytes, deopt rate |
| Robustness | long-run memory slope, crashes, correctness failures, limits |

Adopt an optimization only if it passes correctness and safety gates and produces a statistically credible improvement on a declared target workload. Establish regression budgets from baseline variability before experiments; report tradeoffs and individual workload regressions, not only aggregate averages. Report speedup as baseline time / PXP time, memory change with explicit denominators, and total system resource usage. No numeric performance targets are asserted as proven. The architectural choices remain hypotheses until measured.
