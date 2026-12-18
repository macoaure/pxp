# Development

Run `make` to see the available commands. `make ci` runs formatting checks,
Clippy, tests, and coverage.

## Agent-readable test results

Install [cargo-nextest](https://nexte.st/docs/installation/) before running
`make test:run` locally. It prints named test results, can list tests as JSON,
and can write JUnit reports with failed-test output for tools to consume
([output formats](https://nexte.st/docs/machine-readable/),
[JUnit configuration](https://nexte.st/docs/machine-readable/junit/)). The
report is written to `build/nextest/ci/junit.xml`; CI uploads it as the
`test-results` artifact.

`make test:list` shows the discovered tests grouped by test binary, including
an explicit `(no tests)` message for empty binaries. `make test:list:json`
provides the same inventory as JSON for tools. Nextest does not run doctests
([documentation](https://nexte.st/docs/running/#footnotes)); add
`cargo test --doc` to `test:run` if PXP gains a library target with docs.

The test directory is currently empty, so nextest is configured to pass when
it finds no tests. Remove `--no-tests=pass` from `test:run` once the
project has tests, so an accidentally empty suite fails CI.

Install [cargo-llvm-cov](https://github.com/taiki-e/cargo-llvm-cov) and the
Rust `llvm-tools-preview` component before running `make test:coverage` locally.
It prints a coverage summary and writes machine-readable LCOV plus browsable HTML
reports under `build/coverage/`. CI uploads these as the `coverage-reports`
artifact. On pushes to `main`, CI generates the README coverage, MSRV, and
edition SVG badges and publishes them to the `badges` branch. Coverage will
remain 0% until tests exercise project code.

Dependency policy checks are deferred until the project has dependencies.
`cargo-deny` can check dependency [advisories, licenses, bans, and sources](https://embarkstudios.github.io/cargo-deny/checks/cfg.html).
