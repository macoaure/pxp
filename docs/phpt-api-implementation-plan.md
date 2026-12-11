# PHPT API Implementation Plan

## Objective

Turn the PHPT runner from a parser/executor for one narrow integer-returning
function into a useful compatibility harness that can produce real PASS
results from a controlled PXP fixture suite.

The runner must remain honest: unsupported PHP behavior is reported as
UNSUPPORTED, parser/runtime failures as ERROR, and only exact observed output
is reported as PASS.

## Current boundary

The executable pipeline currently supports:

- PHP wrapper tags around source;
- a main function;
- integer literals and integer addition;
- return and exact integer EXPECT;
- grouped file execution with incremental terminal output.

The copied PHP basic suite mostly requires top-level statements, output
functions, variables, arrays, request metadata, and PHP extension behavior.
Those features must be added in vertical slices rather than by weakening PHPT
classification.

## Implementation slices

### 1. Output contract

Add a runtime output value and an execution result that can carry both the
returned value and emitted stdout.

Required API concepts:

- OutputBuffer with append and final string access;
- ExecutionResult with value and output;
- echo as a language statement;
- exact PHPT comparison against stdout when EXPECT is present.

Acceptance:

- a source-level echo "Hello World"; executes;
- tests/basic/001.phpt reaches PASS;
- return-only tests remain unchanged.

### 2. Strings and top-level statements

Add quoted string literals and a program-level statement body. Preserve the
existing function body model so function execution remains compatible.

Acceptance:

- string escape handling is explicit and tested;
- top-level echo is executed in source order;
- unsupported string operations remain errors rather than being silently
  accepted.

### 3. Test-owned smoke fixtures

Add a small tests/phpt/ suite containing only currently supported behavior:
integer return, output, multiple output statements, and mismatch reporting.
Keep upstream fixtures under tests/basic/.

Acceptance:

- the smoke suite has passing and intentionally failing cases;
- the group report counts them correctly;
- no upstream fixture is modified to manufacture a pass.

### 4. PHPT expectation modes

Implement EXPECTF only after output buffering is stable, with a small,
documented placeholder set. Keep unsupported placeholders classified instead
of partially matching them.

Acceptance:

- supported placeholders are tested;
- malformed expectation patterns produce ERROR;
- exact EXPECT remains the default and fastest path.

### 5. Variables and control flow

Introduce locals, assignment, comparisons, conditional branches, and loops
through the existing AST to HIR to MIR to bytecode pipeline.

Acceptance:

- variable and branch semantics are tested at the VM boundary;
- PHPT fixtures use output to verify behavior;
- no feature is marked compatible before differential tests exist.

### 6. Harness sections

Add request-context APIs for SKIPIF, INI, ENV, GET, POST, and ARGS. Each
section must have an explicit support state and must not affect execution until
its context is implemented.

Acceptance:

- supported sections influence execution;
- unsupported sections retain their current classification;
- section-specific tests do not leak state between files.

## Delegation boundaries

Codex CLI tasks should be isolated by module:

1. syntax: strings, echo, and top-level statements;
2. core/runtime: output buffer and execution result;
3. compiler/VM: lowering and execution of output;
4. PHPT: stdout expectation and smoke fixtures;
5. documentation: API contracts and compatibility matrix.

Each task must include focused tests and must not modify unrelated slices.

## Validation gates

Every slice must pass:

~~~text
cargo fmt --all -- --check
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo doc --workspace --no-deps --document-private-items --locked
git diff --check
~~~

The first milestone is not performance. It is a real PASS from a PXP-owned
output fixture and from tests/basic/001.phpt, with the current incremental
report still working.
