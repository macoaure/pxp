# pxp-vm

Small register-based interpreter for the first executable PXP slice.

Supported instructions:

- `LoadInt`;
- `AddInt`;
- `Move`;
- `Return`.

The interpreter executes decoded bytecode in a fresh `Value` register frame. It
rejects invalid registers, uninitialized values, missing returns, and integer
overflow. It does not implement a heap, garbage collector, PHP coercions, or
JIT compilation yet.

The integration test covers:

```text
AST → HIR → MIR → bytecode → VM → Value::Int(42)
```
