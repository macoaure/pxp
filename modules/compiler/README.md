# pxp-compiler

Minimal AST -> HIR -> MIR lowering crate. It depends only on the local
`pxp-syntax` crate and intentionally has no runtime, `Value`, VM, or bytecode
dependency.

Run locally with:

```sh
cargo test --manifest-path modules/compiler/Cargo.toml
```

Integration: add both crates as workspace members or path dependencies in the
root project when the repository-level workspace is assembled. This change
intentionally does not edit the root `Cargo.toml`.
