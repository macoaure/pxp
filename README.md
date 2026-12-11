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

The repository currently contains a minimal Rust executable. Runtime features
will be added incrementally, and APIs may change as the project develops.

## Architecture

The source tree follows the language pipeline:

```text
src/
├── lexer/       PHP source into tokens
├── parser/      tokens into the AST
├── ast/         syntax tree types
├── compiler/    AST into executable representation
└── runtime/     execution and PHP value semantics
```

## Getting started

Install [Rust](https://www.rust-lang.org/tools/install), then run the project:

```sh
cargo run
cargo test
```

Feedback, ideas, and contributions are welcome as the runtime takes shape.
