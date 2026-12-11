# pxp-vm

Small register-based interpreter for the first executable PXP slice.

Supported instructions:

- `LoadInt`;
- `AddInt`;
- `Move`;
- `Return`.

Call `pxp_bytecode::verify` before passing bytecode to the interpreter. The VM
accepts only the resulting `VerifiedBytecode` and executes it in a fresh
`Value` register frame.
Runtime errors include invalid registers for a mismatched frame and integer
overflow. It does not implement a heap, garbage collector, PHP coercions, or
JIT compilation yet.

The integration test covers:

```text
AST → HIR → MIR → bytecode → VM → Value::Int(42)
```
