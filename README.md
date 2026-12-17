<p align="center">
  <img src=".github/assets/img/logo.svg" alt="pxp" width="160">
</p>

<p align="center">An opinionated extension of PHP, built in Rust.</p>

<p align="center">
  <a href="https://github.com/macoaure/pxp/actions/workflows/rust.yml">
    <img src=".github/assets/img/badges/workflow.svg" alt="CI workflow status">
  </a>
  <a href="https://github.com/macoaure/pxp/actions/workflows/rust.yml">
    <img src=".github/assets/img/badges/coverage.svg" alt="Test line coverage">
  </a>
</p>

## About PXP

PXP will interpret its own language features and run existing PHP code, keeping
PHP behavior compatible for PHP programs. Its first execution stage will use
the PHP command-line runtime as the compatibility baseline while PXP's language
and interpreter are developed.

## Getting Started

The PXP runner and interpreter are not implemented yet. For now, run the PHP
compatibility example directly:

```sh
php examples/hello.php
```

The supported PHP version, extensions, and runtime configuration are still to
be defined.

## Project structure

- `engine/` — PXP library and language implementation
- `cli/` — `pxp` command-line executable
- `docs/language/` — PHP compatibility, PXP syntax, modules, and semantics
- `examples/` — PHP source examples for the compatibility baseline
- `tests/language/` — future PHP compatibility and PXP language tests
- `.github/assets/img/logo.svg` — project logo
- `.github/assets/img/badges/` — CI status and test coverage badges
- `.github/workflows/` — GitHub Actions workflows

