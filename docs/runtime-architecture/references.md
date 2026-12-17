## 12. Primary references

- PHP cycle collection: https://www.php.net/gc.collecting-cycles
- PHP destructors and fiber behavior: https://www.php.net/oop5.decon
- PHP WeakMap: https://www.php.net/class.weakmap
- Zend GC implementation: https://github.com/php/php-src/blob/master/Zend/zend_gc.c (pin a commit before implementation)
- Rust FFI: https://doc.rust-lang.org/nomicon/ffi.html
- Rust allocator contract: https://doc.rust-lang.org/alloc/alloc/trait.GlobalAlloc.html
- Rust OOM behavior: https://doc.rust-lang.org/std/alloc/fn.handle_alloc_error.html
- Adaptive interpreter: https://peps.python.org/pep-0659/
- Cranelift JITModule: https://docs.rs/cranelift-jit/latest/cranelift_jit/struct.JITModule.html
- mimalloc: https://github.com/microsoft/mimalloc

These references substantiate mechanisms and constraints, not expected PXP performance. No PXP source code was inspected and no benchmarks were executed for this revision.
