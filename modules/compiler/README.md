# pxp-compiler

Minimal AST -> HIR -> MIR -> bytecode lowering crate. It depends on the local
`pxp-syntax` and `pxp-bytecode` crates and intentionally has no runtime,
`Value`, or VM dependency.

Run locally with:

```sh
cargo test --manifest-path modules/compiler/Cargo.toml
```

Integration: add both crates as workspace members or path dependencies in the
root project when the repository-level workspace is assembled. This change
intentionally does not edit the root `Cargo.toml`.
