# Runtime Implementation Guide

Status: proposed work plan. The repository has a PHP-style syntax subset split across Pest files for source roots, lexical rules, literals, expressions, and statements. `pxp --eval` parses arithmetic expressions into an expression tree, lowers them to register bytecode, verifies register initialization, and interprets them. `pxp --run <file>` executes scalar expression statements, `echo`, braced conditionals, and `while`/`for` loops through statement bytecode with verified jump destinations. Expressions embedded in statement bytecode are still evaluated from AST nodes. The implementation has no HIR, PHPT differential runner, or broad PHP compatibility claim. The repository also has name/type modules and an evaluator placeholder. Treat each milestone as a separately reviewable change; do not introduce future layers before a working vertical slice needs them.

## 1. Implementation rules

1. **Choose a compatibility boundary first.** Record the PHP release and exact source revision, the supported syntax and runtime behaviors, platform, extensions, and relevant settings. Until this is pinned, label compatibility decisions provisional and avoid stating that behavior matches PHP generally.
2. **Specify observable behavior before data structures.** For each feature, write examples for success, errors, evaluation order, aliasing, and side effects. Cite the selected PHP behavior in the feature record. A data structure is not the specification.
3. **Keep one semantic owner.** Define coercion, key conversion, comparison, reference behavior, and error construction in runtime operations used by the interpreter and future tiers. Do not reimplement them separately in CLI code, compiler lowering, or JIT helpers.
4. **Deliver vertical slices.** A slice parses a small program, analyzes it, executes it, reports failures, and has tests. Prefer adding one coherent operation end to end over building a large unused abstraction layer.
5. **Make unsupported behavior explicit.** A parser or runtime must return an unsupported-feature diagnostic where it can identify the construct. It must never silently substitute a nearby behavior.
6. **Measure before specializing.** Keep the portable interpreter as the semantic reference. Add caches, specialized storage, allocator changes, or machine code only after correctness is stable and a repeatable workload shows a need.

## 2. Current code and target boundaries

Current responsibilities live under `engine/language/`: `source` owns source files and positions; `syntax` owns parsing and syntax trees; `names` and `types` own their current analyses; `execution` contains the current evaluator and values; `modules` owns module lookup/import/export behavior. `cli/` owns command-line entry points. Keep these boundaries as the starting point, but do not let the evaluator become the eventual home for bytecode, heap policy, or JIT behavior.

The proposed runtime adds focused modules when their first vertical slice requires them:

```text
engine/language/
  syntax/       parser, AST, syntax diagnostics
  names/        name resolution
  types/        type checks/inference when specified
  compiler/     HIR and lowering
  bytecode/     instruction model, builder, verifier, disassembler
  runtime/      values, collections, objects, references, semantic operations
  memory/       heap, allocation budgets, collection and finalization
  vm/           frames and portable interpreter
  jit/          optional compiled tiers, only after interpreter parity
  test_support/ differential helpers when the test harness needs them
```

This is a target map, not an instruction to create empty directories now. `mod.rs` and `engine/lib.rs` should wire and export focused APIs only. The CLI may call a public engine entry point; lower-level engine modules must not depend on `cli`.

Dependency direction for the first VM is:

```text
syntax -> source
compiler -> syntax + names + bytecode
bytecode verifier -> bytecode data types
vm -> bytecode + runtime
runtime -> memory primitives
cli -> public engine execution API
```

Keep bytecode verification independent from interpreter state. Keep runtime semantics independent of the VM; if destructors need execution, return explicit finalization work to an executor boundary instead of importing the VM into the heap module.

## 3. Milestone 0: pin the language contract

Before implementing runtime architecture, create a small compatibility decision record and a feature matrix. For every selected feature, record: PHP version and configuration; accepted syntax; result/value behavior; error or warning behavior; observable order; PXP status (`planned`, `implemented`, `unsupported`, or `known difference`); and links to tests.

Start with a bounded scalar subset that can prove the pipeline: literals, assignments, arithmetic, comparisons, branches, and a limited function-call form only if the parser and analyzer can support it cleanly. Define exact integer overflow, division, coercion, truthiness, output, and error behavior for that subset. Do not declare an entire PHP version supported based on this slice.

**Exit evidence:** the selected reference PHP build and invocation are reproducible, and each implemented syntax feature has a compatibility example and test expectation.

## 4. Milestone 1: source to portable execution

Implement the smallest complete path through the engine:

```text
source -> parser/AST -> semantic validation -> HIR -> bytecode -> verification -> VM -> output/diagnostic
```

### 4.1 HIR and lowering

Add HIR only when AST-to-execution logic needs a stable semantic representation. HIR should make evaluation order explicit, represent lvalue reads/writes distinctly from rvalues, and preserve source spans. Lower one AST construct at a time. Reject constructs outside the subset with a located diagnostic.

Avoid embedding execution policy in AST nodes. Keep source locations available through HIR and bytecode so runtime errors can point back to source. Record decisions about evaluation order in tests, especially when expressions contain calls or mutations.

### 4.2 Bytecode and verifier

Start with an in-memory instruction representation that is simple to inspect and execute. Give each instruction a documented operand contract. Include constants, branch destinations, source locations, and enough metadata to report runtime errors. Keep serialization out of the first slice.

Before executing a bytecode function, verify all structural invariants that could cause invalid indexing or invalid control flow: instruction and constant bounds, valid jump destinations, operand kinds, register initialization, function/exception metadata consistency, and checked size calculations. The interpreter should accept only verified code through a narrow API. If cached or external bytecode is later introduced, the same verifier remains mandatory at that trust boundary.

### 4.3 Portable interpreter

Use contiguous frame slots and a straightforward exhaustive instruction dispatch. Specify for every instruction its inputs, outputs, effects, error path, and ownership behavior. Reuse runtime semantic helpers for operations such as addition and comparison. Keep instruction dispatch free of PHP-specific coercion details.

Propagate runtime errors as structured results containing a kind and source location. Define how frames unwind and which initialized slots are released before implementing throwing operations. Do not rely on Rust unwinding as PHP exception semantics.

### 4.4 CLI integration

The CLI should read input, invoke the public engine API, and render its result or diagnostic. It should not parse or execute language semantics itself. Keep exit codes and stdout/stderr behavior specified in the compatibility tests. Preserve existing CLI behavior where it is already defined.

**Exit evidence:** valid subset programs match the selected PHP reference on result/output and exit behavior; malformed or unsupported constructs fail with stable diagnostics; malformed bytecode is rejected before VM execution.

## 5. Milestone 2: values, slots, and ownership

Choose a value representation from measured needs, not from the proposed 16-byte target alone. First document the valid value states and ownership contract. Null, booleans, integers, and floats can begin inline; heap values can use an internal reference form hidden behind runtime APIs.

Implement ownership primitives as ordinary operations with explicit preconditions: retaining a shared value, releasing an owned value, moving a value between slots, borrowing for a bounded operation, and replacing an initialized slot. Distinguish initialized from uninitialized frame slots. Ensure early returns and language errors release all initialized owned values exactly once.

Do not implement PHP references as Rust references. Model a reference cell as an explicit runtime object so multiple variables or array entries can point to the same cell. Keep object identity separate from copy-on-write storage sharing. Implement array/string mutation through an lvalue-aware operation so COW and aliases remain observable in one place.

Start with strings and ordered general arrays only when the feature matrix calls for them. For arrays, specify key conversion, insertion order, append behavior, overwrite behavior, iteration during mutation, and reference entries before choosing the representation. Add packed storage only when tests prove a safe materialization path for all mutation and alias cases in scope.

**Exit evidence:** aliasing and mutation tests pass; frame cleanup tests cover normal return and every error exit; internal ownership assertions detect double release, stale slots, and invalid state transitions in debug builds.

## 6. Milestone 3: object lifetime and memory policy

Introduce heap allocation budgets alongside the first heap-backed value so later code does not need to retrofit accounting. Keep budget accounting per isolate or execution context; do not rely on replacing Rust's global allocator to infer ownership. Use checked arithmetic and fallible reserve operations where supported, and make reservation rollback explicit on failure.

Add objects, closures, resources, and finalization incrementally. Give each object a stable identity while it is observable. Specify destructor ordering, reentrancy, exceptions during destruction, resurrection, and shutdown behavior against the selected PHP version before implementing cycle collection. Do not hold mutable Rust borrows across user callbacks.

If reference counting is selected, add cycle collection only after all heap edge types have a trace operation and all roots are enumerated, including live frames, suspended fibers, globals, pending exceptions, native handles, and temporary roots. Use an iterative worklist with bounded auxiliary memory. Keep discovery, user finalizer execution, and storage reclamation as separate steps; test resurrection before reclaiming candidates.

**Exit evidence:** allocation-limit tests distinguish a PXP budget error from process-level allocation failure; repeated object graphs stabilize; cycles, destructor side effects, exceptions, resurrection, and shutdown match the feature contract.

## 7. Milestone 4: persistence and optional tiers

Add isolate/request separation only when the CLI execution model requires repeated requests or a host embedding API. Define thread affinity and roots before adding fibers. Do not share mutable values across isolates. Share immutable code metadata only after its lifetime and accounting are explicit.

For an adaptive interpreter, keep profiling and specialization metadata isolate-local and separate from immutable bytecode. Every fast path must guard all assumptions before producing observable effects and fall back to the generic operation on a guard failure. Bound cache size and define megamorphic backoff.

For a JIT, first establish a compiler-independent execution contract: value ABI, helper calls, ownership/root maps, safepoints, exception/status convention, and frame reconstruction. Implement a baseline tier before optimizing SSA. Keep a no-JIT path on every supported platform. Every speculative exit must restore a valid interpreter state and have a test that forces it.

Only retain a tier or optimization if differential tests pass and representative benchmarks show a repeatable end-to-end gain after compilation cost and memory are included.

## 8. Change checklist

For each feature or refactor, identify before editing:

- AST/parser and diagnostic changes.
- HIR/lowering and bytecode/verifier changes, if the feature executes through the VM.
- Runtime semantic helper and ownership effects.
- CLI/public API changes.
- Valid, invalid, differential, and regression fixtures.
- Documentation and feature-matrix status.
- Fuzz target or failure-injection point for parsers, bytecode, ownership, or allocation code.
- Benchmark workload only when making a performance claim.

A feature is complete when all affected callers use the shared implementation, behavior is tested at the externally visible boundary, diagnostics remain located, and unsupported cases still fail explicitly.
