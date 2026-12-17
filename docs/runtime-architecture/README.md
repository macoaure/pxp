# PXP Runtime Architecture (proposed)

Status: proposed architecture; performance claims have not been validated. These documents describe a possible independent Rust implementation of PHP. They are design guidance, not implemented guarantees. The PHP reference version, supported syntax boundary, and target platform remain open decisions.

## Reading map

- [Overview, scope, and runtime flow](overview.md)
- [Value representation and ownership](values-and-ownership.md)
- [Memory management, budgets, GC, and finalization](memory-management.md)
- [Bytecode, verification, compiler, and interpreter](bytecode-and-interpreter.md)
- [Adaptive execution and JIT tiers](adaptive-execution-and-jit.md)
- [Module boundaries and dependency directions](module-boundaries.md)
- [Code cache, persistence, and native FFI](cache-persistence-and-ffi.md)
- [Delivery roadmap](delivery-roadmap.md)
- [Validation and performance gates](validation-and-performance.md)
- [First milestone and exclusions](first-milestone.md)
- [Primary references](references.md)
- [Runtime implementation guide](implementation-guide.md)
- [Runtime testing guide](testing-guide.md)

The design layers are intended to compose in order: compatible semantics and value ownership; a verified bytecode and portable interpreter; explicit memory and lifecycle behavior; then profiling, specialization, and optional JIT compilation. Each optimization remains conditional on parity and measured benefit.
