## 7. Modules and dependency boundaries

```text
modules/
  syntax/          lexer, parser, AST, source positions
  bytecode/        format, builder, verifier, disassembler
  compiler/        HIR, lowering, SSA, analyses, transforms
  memory/          allocation budgets, backends, arenas, heap storage
  runtime/         Value, strings, arrays, objects, refs, RC, GC, resources,
                   isolate, roots, finalization and semantic operations
  vm/              frames, interpreter, dispatch, adaptive side tables
  jit/             Cranelift lowering, code cache, guards, deopt metadata
  code_cache/      portable artifacts, loader, versioning, eviction
  stdlib/          PHP builtins and native adapters
  ffi/             versioned C ABI, opaque handles, ownership contract
  sapi/            CLI first; web/worker adapters later
  test_support/    PHPT runner, differential harness, fuzz targets
  benchmarks/      workloads, pinned manifests, raw measurements
```

Arrows mean depends on: compiler -> syntax + bytecode; vm -> bytecode + runtime; runtime -> memory; jit -> compiler + bytecode + runtime; code_cache -> bytecode; host/SAPI -> vm + runtime + optional jit; ffi -> runtime + public execution interface. runtime and memory do not depend on vm, compiler, jit or ffi. Runtime finalizers execute through a narrow host/execution callback or return a finalization work item to the executor; do not introduce a circular dependency or skip reentrancy handling. Bytecode verification must not depend on a mutable interpreter. Shared runtime helpers provide one contract to all tiers.
