# Repository Guidelines

## Project Structure & Module Organization

The Rust library lives under `engine/` and the executable under `cli/`; Cargo intentionally avoids `src/`. Prefer concise, conventional folder names (`cli`, not `command_line`; `source`, not `source_code`), then nest focused subdomains. Follow `CONTRIBUTING.md` dependency rules. Docs, examples, fixtures, and GitHub files live in `docs/language/`, `examples/`, `tests/language/{valid,invalid}/`, and `.github/`.

## Rust File Responsibilities

Every Rust file **MUST** be minimal and own one responsibility. Separate parsing, types, name resolution, execution, and diagnostics into folders/modules. Add nested levels for real subdomains; avoid flat catch-alls and arbitrary nesting. Keep module roots for wiring and exports.

For example, nest checking under types and resolution under imports:

```text
engine/language/
├── types/
│   ├── checking/
│   │   ├── expressions.rs
│   └── inference.rs
└── modules/
    └── imports/
        └── resolution.rs
```

## Declarative Files and Assets

Apply the same rule outside Rust: `.pest` for grammar, one language table per TOML, one workflow per YAML, and one image per asset. Nest by responsibility, not in catch-all config folders. Paths below are illustrative except the existing logo.

```text
language-definitions/
├── operators/arithmetic.toml
└── types/scalars.toml
.github/
├── workflows/rust-check.yml
└── assets/img/logo.svg
engine/language/syntax/grammar/pxp.pest
```

GitHub Actions workflows use `.github/workflows/` (plural).

## Build, Test, and Development Commands

- `cargo check` — compile the Rust library and CLI.
- `cargo test` — run Rust tests (the test harness is still being developed).
- `cargo fmt -- --check` — check Rust formatting; run `cargo fmt` to apply it.
- `cargo clippy --all-targets -- -D warnings` — lint all Rust targets.
- `php examples/hello.php` — run the PHP compatibility example with PHP CLI.

Use `rsspec` for Pest-like named specs with nested `describe`, `context`, and `it` blocks. Configure its integration-test target with `harness = false` when adding the first spec file.

`pxp --eval` executes numeric expressions and `pxp --run <file>` executes the documented Phase 1 scalar statement subset. Neither entry point implies general PHP compatibility.

## Coding Style & Naming Conventions

Use Rust 2021 and `rustfmt`; `.editorconfig` defines indentation for Rust and declarative files. Name modules/files/functions `snake_case` and types/traits `UpperCamelCase`. Keep items private by default. `pxp.pest` is a partial draft; do not duplicate language facts in Rust.

## Testing Guidelines

Use `cargo test`; no coverage requirement or full language harness exists yet. Prefer descriptive `rsspec` specs as the harness is introduced. Put passing and failing fixtures in `tests/language/valid/` and `tests/language/invalid/`; cover compatibility and diagnostics.

## Commit & Pull Request Guidelines

Follow `:gitmoji: type(scope): subject`, e.g. `:memo: docs: define PHP compatibility`; use a lowercase imperative subject and explain why in the body. PRs summarize changes, verification, compatibility impacts, and related issues. Add screenshots for visual changes.

## Architecture Status

PXP aims to extend PHP while preserving behavior. PHP 8.5 is the syntax reference for the first executable subset; a full compatibility boundary remains undecided. Docs must distinguish goals, drafts, and implemented behavior.
