# Benchmark methodology

This document defines how to measure runtime performance in PXP. It is a
protocol, not a performance claim. Results are comparable only when the
recorded environment, workload, build, and baseline are the same.

## Scope and baseline

The reference point for regression comparisons is commit `abc9297` (`split
runtime modules by subject`). Record the exact commit under test as well; do
not use a moving branch name as a baseline.

The repository now contains Criterion targets for `syntax`, `compiler`,
`core`, `bytecode`, and `vm`. `cargo test --workspace --release` remains a
build/execution sanity check, not a runtime benchmark; do not report its
elapsed time as a performance metric.

## Reproducible environment

Every result must include these fields:

| Field | Example / rule |
| --- | --- |
| Date and timezone | ISO 8601, including offset |
| PXP revision | Full `git rev-parse HEAD` output |
| Baseline revision | `abc9297` or the full resolved object ID |
| Worktree state | `git status --porcelain=v1`; require clean state for published results |
| Host | OS/distribution and kernel; CPU model, architecture, core/thread count |
| CPU controls | Governor, turbo/boost state, frequency policy, and whether the machine is idle |
| Memory | Total RAM and relevant NUMA/affinity information |
| Rust toolchain | `rustc -Vv`, `cargo -V`, and `rustup show active-toolchain` |
| Dependency state | `Cargo.lock` revision and whether offline mode was used |
| Build profile | `debug` or `release`, plus any `RUSTFLAGS`/profile overrides |
| Harness | Criterion version, benchmark target, sample count, warm-up, measurement time |
| OS noise | Background load, power source, VM/container/CI status |

For stable local measurements, use a release build, keep the machine on AC
power, close unrelated CPU-heavy processes, pin the process to a known CPU set
when practical, and run enough repetitions to expose variance. If CPU
frequency or isolation cannot be controlled, record that fact and downgrade
the result to review evidence rather than a release gate.

Capture the environment with:

```sh
date --iso-8601=seconds
git rev-parse HEAD
git status --porcelain=v1
rustc -Vv
cargo -V
rustup show active-toolchain
uname -a
lscpu
```

## Datasets

Datasets are deterministic programs generated from a fixed seed. The seed,
generator version, input bytes, and resulting instruction count must be stored
with the result. Unless a benchmark explicitly tests parsing, exclude file I/O
and report the generated input size separately.

Use these workload sizes for the first scalar VM/compiler suite:

| Dataset | Purpose | Program shape | Target size |
| --- | --- | --- | --- |
| XS | call/setup and fixed overhead | one function, one returnable integer expression | 1–16 bytecode instructions |
| S | small ordinary execution | one function, short chain of integer additions | 17–128 instructions |
| M | representative steady state | one function, repeated additions and moves | 129–1,024 instructions |
| L | throughput and allocation pressure | repeated independent scalar expressions | 1,025–8,192 instructions |
| XL | scaling and tail behavior | generated multi-function program with repeated scalar work | 8,193–65,536 instructions |

The generator must keep semantics constant across sizes: integer values must
fit the supported representation, no overflow is intentionally triggered, and
the expected return value must be checked. Add a separate error/overflow suite
when error-path performance matters; never mix it into the successful-path
datasets.

Each benchmark iteration must construct or load its input consistently. Use a
separate benchmark for compile-only, execute-only, and end-to-end
`AST → HIR → MIR → bytecode → VM` work so a faster stage cannot hide a slower
one.

The VM benchmark is execute-only: each `VerifiedBytecode` workload is encoded
and verified once before `b.iter`; each iteration calls `execute` on that
prebuilt bytecode. The current VM API creates and initializes its register
frame inside `execute`, so frame setup cannot be measured separately without a
production API change. The benchmark therefore separates instruction costs
with these workloads:

| Criterion filter | Shape | Registers | Instruction count |
|---|---|---:|---:|
| `execute/add_int/{N}` | Two loads, `N - 3` additions, return | 2 | 4, 256, 4096 |
| `execute/move/{N}` | Two loads, `N - 3` moves, return | 2 | 4, 256, 4096 |
| `execute/load_int/{N}` | Two loads, `N - 3` loads, return | 2 | 4, 256, 4096 |

`move` and `load_int` provide dispatch-oriented controls for the `add_int`
path; they are not frame-setup-only measurements.

## Commands

Run the correctness gate before collecting numbers:

```sh
cargo test --workspace
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
```

Build and run release tests for a smoke check:

```sh
cargo test --workspace --release
```

Use a named baseline and the same options for both revisions:

```sh
cargo bench -p pxp-syntax --bench ast -- --save-baseline abc9297
cargo bench -p pxp-compiler --bench pipeline -- --save-baseline candidate
cargo bench -p pxp-core --bench value -- --save-baseline candidate
cargo bench -p pxp-bytecode --bench bytecode -- --save-baseline candidate
cargo bench -p pxp-vm --bench vm -- --save-baseline candidate
```

Run only one dataset or stage by its Criterion filter, for example:

```sh
cargo bench -p pxp-vm --bench vm -- 'execute/add_int/256' --save-baseline candidate
```

Criterion output and its `target/criterion/` directory are the primary source
for confidence intervals, samples, and comparisons. Preserve the generated
report or export its summary alongside the environment record.

For hardware-counter evidence, first compile the same release benchmark
binary, then run that binary directly under `perf` (the exact path is printed
by `cargo bench --no-run`):

```sh
cargo bench --workspace --bench runtime --no-run
perf stat -r 10 -d -- \
  target/release/deps/vm-<hash> 'execute/add_int/256'
```

If the benchmark binary does not accept the filter/options shown above, use
the harness's documented equivalent and record the exact command. Collect at
least `cycles`, `instructions`, `branches`, `branch-misses`, and cache-miss
counters when the host exposes them. `perf` counters complement Criterion;
they do not replace its repeated timing analysis.

## Metrics

Report at minimum:

- wall-clock time per iteration (median and the reported confidence interval);
- throughput, defined as input instructions or operations per second;
- relative change from `abc9297`, calculated as
  `(candidate - baseline) / baseline * 100%`;
- sample count and measurement duration;
- standard deviation or median absolute deviation when available;
- for `perf`, cycles/iteration, instructions/iteration, IPC, branch-miss rate,
  and cache-miss rate.

Use the same unit and iteration definition for both revisions. Do not compare
Criterion's raw sample count with a `perf` process-wide count without dividing
by the same number of completed iterations.

## Statistical interpretation

Treat a result as a distribution, not a single fastest or slowest sample.
Prefer the median for skewed timings and inspect the full confidence interval.
A change is meaningful only when the candidate and baseline distributions are
separated enough that the result is unlikely to be measurement noise, the
direction is consistent across repeated runs, and no workload-size boundary
contradicts it.

Use this practical interpretation:

- **Pass:** no material regression; for a claimed improvement, the estimate and
  confidence interval support the direction and the correctness gate passes.
- **Review:** a small or noisy change, overlapping intervals, high variance, or
  a result dependent on one dataset/host. Repeat on a controlled host and
  inspect the benchmark and generated workload before merging.
- **Block:** a reproducible regression of 5% or more in any representative
  dataset, a regression above 10% in XS overhead, a correctness failure, or a
  result that cannot be reproduced from the recorded command and environment.

The thresholds are triage gates, not proof of causality. A smaller regression
can block when it affects a latency-critical path; a larger result can remain
under review only when a documented, intentional trade-off is approved.

## Result record

Store one Markdown or JSON record per comparison containing:

1. the environment fields above;
2. baseline and candidate full revisions;
3. dataset seed, generator revision, input and instruction counts;
4. exact build and benchmark commands;
5. Criterion report location and `perf` output, if collected;
6. median, interval, variance, throughput, and relative change for every case;
7. the pass/review/block decision and an explanation for exceptions.

Do not commit `target/` artifacts or machine-specific raw output unless a
separate artifact policy requires it. The committed methodology should remain
stable while result records identify the exact toolchain and workload used.
