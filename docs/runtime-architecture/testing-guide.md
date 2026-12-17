# Runtime Testing Guide

Status: proposed strategy. `cargo test`, formatting, and Clippy are available through the Rust project. Tests cover arithmetic expressions, scalar values, statement parsing, and execution of the Phase 1 subset through `pxp --run <file>`. There is no PHP differential runner yet; `tests/language/valid/` and `invalid/` remain placeholders. The procedures below distinguish checks that work today from harnesses to build as the runtime grows.

## 1. Testing goals

Testing must establish three different claims independently:

1. **PXP internal correctness:** modules preserve their invariants and diagnostics.
2. **PHP compatibility:** PXP matches a pinned PHP build for the supported subset.
3. **Performance:** a declared workload improves under reproducible measurement.

Passing Rust unit tests establishes only the first claim. A benchmark does not establish compatibility. An unsupported PHP feature must be reported as unsupported, not counted as a passing compatibility case.

## 2. Test layers

### 2.1 Unit tests

Keep tests close to the smallest owner of the behavior. Test pure operations directly: parser productions, source spans, name resolution, type rules, key conversion, arithmetic helpers, ownership transitions, bytecode encoding, verifier rules, and instruction semantics. Use table-driven cases for finite rule sets and explicit expected diagnostics rather than broad snapshots that hide the relevant detail.

For ownership and memory code, add debug assertions for invariants and tests for both success and failure paths. A test should assert which resources were released and when, not merely that no panic occurred.

### 2.2 Integration tests

Use integration tests for public engine behavior and end-to-end language programs. Keep source fixtures under `tests/language/valid/` and `tests/language/invalid/`, grouped by feature when the set grows. Each fixture should state its expected result/output or expected diagnostic. Keep fixture names descriptive and minimal; isolate one behavior per fixture unless interactions are the point of the test.

Valid fixtures should run through the real source loader, parser, semantic passes, and executor. Invalid fixtures should check both failure category and source location. Do not test only internal AST construction when the user-visible behavior depends on parsing source text.

### 2.3 Differential tests against PHP

Build a runner that executes the same small program under PXP and the pinned PHP binary. Store the PHP binary/version/configuration in a reproducible manifest or CI environment; never rely on whichever `php` happens to be on PATH for a compatibility claim.

For each case compare the observables selected by the compatibility contract:

- stdout and stderr bytes, unless a documented normalization applies;
- exit status;
- returned value where the harness can capture it;
- error/warning class and source location where available;
- order of visible side effects, including destructor output;
- reference identity or alias effects when the feature is in scope.

Normalize only known nondeterminism (for example, an explicitly variable temporary path) and record every normalization. Do not normalize whitespace, warnings, or ordering just to make a case pass. Record a mismatch with the PHP version/configuration, PXP revision, fixture, and minimized input.

The feature manifest should distinguish `pass`, `fail`, `unsupported`, and `known difference`, include the PHP version, and require a reason for unsupported or known-difference entries. CI must not silently skip failed or missing cases.

### 2.4 Property and differential fuzzing

Add fuzzing when a parser, verifier, ownership graph, or semantic operation has enough implementation to exercise. Keep targets narrow:

- parser: arbitrary bytes must produce a bounded result or diagnostic, never hang or panic;
- bytecode decoder/verifier: arbitrary artifact bytes must reject safely or yield verified code; never execute unverified bytes;
- semantic differential generator: generate small bounded programs from implemented syntax, then compare PXP with reference PHP;
- ownership/GC: generate bounded object graphs and mutations, then assert invariants and compare observable destruction behavior where the reference contract is known.

Seed generators with regression cases. Minimize every failure and add the reduced case to the permanent fixture suite. Fuzzing is supplemental; a green fuzz run does not prove complete semantics.

### 2.5 Tier parity tests

Once adaptive or compiled execution exists, run the same corpus with each tier selected explicitly: generic interpreter, adaptive interpreter, baseline JIT, and each optimizer configuration. Provide controls to disable tiers and force guards/deoptimization. Compare externally visible results and errors, not internal instruction counts alone.

For every speculative guard, include at least one test where it succeeds and one where it fails. Ensure guard failure occurs before side effects or resumes at a state that will not repeat completed effects. For deoptimization, assert reconstructed locals, aliases, exception state, and source location.

## 3. Required semantic test patterns

Add cases for the following whenever the feature enters the supported subset:

- **Evaluation order:** side-effecting operands, function calls, short-circuit conditions, assignment targets, and exception timing.
- **Numeric behavior:** integer boundaries, overflow, negative values, division by zero, float conversions, comparisons, and coercions selected by the target PHP version.
- **Strings:** empty/binary strings, embedded NUL, byte length, mutation or concatenation, and invalid text encodings if text operations are supported.
- **Arrays:** integer/string key conversion, insertion order, append index, overwrite, deletion/tombstones, iteration mutation, nested arrays, and references.
- **Aliasing:** assignment copy behavior, explicit reference cells, object identity, COW separation, nested aliases, and mutation through each lvalue form.
- **Errors and unwinding:** invalid operands, missing names, nested calls, exceptions, `finally`, cleanup of partially initialized frames, and source locations.
- **Lifetime:** acyclic release, cyclic graphs, weak references, finalizer ordering, destructor exceptions, reentrancy, resurrection, and shutdown.
- **Isolation/persistence:** request reset, suspended roots, stale handles, cross-isolate rejection, code-cache invalidation, and long-running memory stability.
- **JIT:** interpreter/JIT parity, guard invalidation, forced deopt, active-frame code retirement, and no-JIT fallback.

Do not build all these cases before the corresponding semantics are implemented. The list defines coverage obligations as scope expands.

## 4. Verifier and memory safety checks

A bytecode verifier test suite should include one malformed case per invariant: truncated instruction, invalid opcode, out-of-range constant/register, jump into an operand, invalid branch target, uninitialized read, inconsistent call metadata, overflowing size, excessive nesting/size, and malformed exception range. Assert rejection occurs before interpreter entry. Add property-based or fuzz tests that ensure arbitrary input never indexes out of bounds or allocates without a configured limit.

For ownership, exercise every transition in isolation and in frame-level tests: retain/release, move, replace, borrow scope, root/unroot, error cleanup, and repeated cleanup prevention. Add failure injection at each fallible growth point and verify reservations and roots roll back. For GC, assert all runtime edge types are traced and roots prevent collection; test that finalizers run once and storage is not reclaimed before resurrection is decided.

Use Miri for Rust components it supports, especially unsafe representation/storage helpers. Run ASan/UBSan for applicable native or FFI code where the build supports them. These tools complement semantic tests; they do not validate PHP compatibility or generated machine code. JIT machine code requires execution tests on each supported target and explicit executable-memory/code-retirement checks.

## 5. Benchmarks and performance claims

Create benchmarks only for a stated question, with the workload, reference implementation, and metric defined in advance. Keep benchmark inputs and scripts under a dedicated benchmark area when they are introduced; save raw output with environment metadata. Compare PXP to the exact pinned PHP build, with OPcache/JIT settings stated. Separate cold startup/compile time from warm throughput and include code-cache and memory cost.

Measure workloads independently: tiny CLI startup, scalar loops, string/JSON work, dense and mixed arrays, objects/references, cycle collection, allocation churn, and persistent workers as those features become supported. Avoid a single aggregate score that hides regressions. Report repetitions, warmup, machine/OS/compiler flags, CPU affinity when used, variance, and baseline/PXP denominators. Do not claim general PHP superiority from a narrow microbenchmark.

Accept an optimization only when:

1. all compatibility and safety gates for the affected feature pass;
2. the benchmark is repeatable and compares equivalent semantics;
3. the end-to-end gain exceeds measurement noise on the declared workload;
4. memory/code-cache cost and regressions on other workloads are reported;
5. the generic interpreter fallback remains correct.

## 6. Commands and CI

Run the checks currently defined for the repository:

```sh
cargo fmt --all -- --check
cargo test
cargo clippy --all-targets -- -D warnings
```

The CI workflow also runs coverage via `cargo llvm-cov --all-targets --locked`; reproduce that check when changing the harness or CI configuration. `cargo test` currently exercises Rust tests only. The planned fixture/differential/fuzz commands should be added to CI only after their runners exist and can run deterministically.

For local PHP reference checks, invoke the pinned binary and configuration explicitly. The command `php examples/hello.php` checks the existing PHP example; `cargo run -- --run examples/hello.php` exercises PXP only for syntax within its documented subset.

## 7. Pull request test record

For each implementation change, report:

- behavior added or changed and the compatibility boundary;
- focused tests and commands run;
- differential reference version/configuration, if applicable;
- negative/error-path coverage;
- fuzzing or failure injection performed, if relevant;
- benchmark method and raw result, only if claiming performance;
- unsupported cases and known differences introduced or discovered.

If a required check cannot run, state the exact blocker and do not describe it as passing.
