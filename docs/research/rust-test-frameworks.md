# Rust Test Frameworks for PXP

## What “Pest style” means

Pest PHP's readable style combines named `it()` tests, nested `describe()` groups, and fluent expectations. The [Pest test guide](https://pestphp.com/docs/writing-tests) and [expectations guide](https://pestphp.com/docs/expectations) describe those conventions.

## Options reviewed

| Crate | Style | Fit |
|---|---|---|
| [`rsspec`](https://docs.rs/rsspec/latest/rsspec/) | `describe`, `context`, `when`, `it`, lifecycle hooks, and table cases | Closest match to Pest's named nested tests. Uses Rust assertions and a closure-based spec tree. |
| [`rstest`](https://docs.rs/rstest/latest/rstest/) | Fixtures and parameterized Rust tests | Useful when test setup or repeated cases become verbose; does not provide describe/it groups. |
| [`rstest-bdd`](https://docs.rs/rstest-bdd/latest/rstest_bdd/) | Gherkin `Feature` / `Scenario` / `Given` / `When` / `Then` files | Best when tests should read as behavior specifications, but requires separate `.feature` files and Rust step definitions. |
| [`googletest`](https://docs.rs/googletest/latest/googletest/) | Matcher-based assertions | Adds expressive assertions, but not Pest-style suite organization. |

## Recommendation

Use `rsspec` for Pest-like, human-readable Rust specs, with nested `describe` / `context` blocks and named `it` cases. Keep language compatibility examples in `tests/language/` as fixtures and point specs at them when the parser and runner exist. Add `rstest` only if fixture injection or parameterized Rust tests later remove duplication. Use `rstest-bdd` if the project chooses Gherkin `.feature` files as the main behavior specification format.

`rsspec` 0.7.1 was the current release when reviewed; it is a relatively new project, so reassess maintenance and API stability before building extensive test infrastructure around it. No custom harness target is configured yet; add one when the first `rsspec` spec file is introduced.
