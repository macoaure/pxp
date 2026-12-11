<p align="center">
  <img src=".github/assets/img/logo.svg?v=2" alt="pxp logo" width="160">
</p>

<p align="center">An experimental PHP runtime written in Rust.</p>

> ⚠️ **WARNING:** pxp is under development and is not an official replacement for PHP. It is not ready for production use.

## About

pxp explores the foundations of a PHP runtime in Rust, with a personal take on
how PHP could be executed. The project is intentionally small while its core
design is being worked out.

## Current status

The repository currently contains small Rust crates for syntax, compilation,
core values, register bytecode, and an initial scalar interpreter. Runtime
features will be added incrementally, and interfaces may change as the project
develops.

The current architectural rationale, invariants, benchmark evidence, and
deferred alternatives are recorded in
[`docs/implementation-decisions.md`](docs/implementation-decisions.md).

## Architecture

The source tree follows the language pipeline:

```text
modules/
├── syntax/      AST types, split by syntax subject
├── compiler/    HIR, MIR, and lowering passes
├── core/        values, tags, ownership, and heap identities
├── bytecode/    instructions, codec, validation, and disassembly
└── vm/          initial register-based interpreter

Each crate keeps `src/lib.rs` as a small composition and re-export file.
Implementation subjects live in separate files, and behavior tests live under
the crate's `tests/` directory.
```

## Getting started

Install [Rust](https://www.rust-lang.org/tools/install), then run the project:

```sh
cargo run
cargo test --workspace
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
```

The first executable slice accepts one source file and runs its single `main`
function:

```sh
pxp path/to/program.pxp
```

For example, a supported file is `function main() { return 20 + 22; }`, which
prints `42`. The current executable slice also supports top-level string
`echo` statements. Variables, control flow, and other language features are
not supported.

### PHPT tests

PXP has a minimal PHPT foundation. `--TEST--`, `--FILE--`, and exact
`--EXPECT--` tests containing integer-returning `main` or top-level string
`echo` are reported as `PASS` or `FAIL`. PHP wrapper tags are accepted in
`--FILE--`. `--SKIPIF--` is reported as `SKIP`; `--EXPECTF--`, `--POST--`,
`--INI--`, and `--CLEAN--` are reported as `UNSUPPORTED`. Malformed files
and source errors exit non-zero.

Run one test with:

```sh
cargo run -- --phpt tests/basic/004.phpt
```

Run multiple files or an entire directory with one final aggregate report:

```sh
cargo run -- --phpt tests/basic/001.phpt tests/basic/004.phpt
cargo run -- --phpt tests/basic
```

Each file is printed with its status and elapsed time. The final line reports
`PASS`, `SKIP`, `UNSUPPORTED`, `FAIL`, `ERROR`, and total elapsed time. A group
returns non-zero when at least one test fails or cannot be executed.

The report is incremental and scroll-friendly: results are emitted as each file
finishes, without clearing the terminal or using an alternate screen. When
stdout is a TTY, statuses use colors; output is plain when redirected. The
layout adapts to `COLUMNS`, terminal size, or an 80-column fallback.

The public `execute_phpt_files` API provides the same grouped execution behavior
to Rust callers.

The source API `execute_source_with_output` returns both the runtime value and
an `OutputBuffer` containing emitted stdout.

Tests are organized by seam rather than colocated with implementation:

```text
modules/*/tests/
├── syntax/      AST construction
├── compiler/    AST → HIR → MIR lowering
├── core/        value layout and ownership behavior
├── bytecode/    encoding, validation, and disassembly
└── vm/          instruction execution and pipeline integration
```

Feedback, ideas, and contributions are welcome as the runtime takes shape.
