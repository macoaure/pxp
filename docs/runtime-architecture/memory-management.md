## 4. Memory subsystem

### Implementation status

The current code in `engine/language/memory/` implements shared request/isolate byte accounting with per-domain live and peak totals, fallible reservations for execution and heap buffers, and a stable generational heap with explicit retain/release, isolate-checked weak handles, root stacks, bounded candidate buffering, iterative trial deletion, and deferred finalizer work. Finalizer callbacks are returned to the executor as handles; the heap does not call user code itself. The execution `Value` type includes inline scalar values and strings, but language values are not backed by this heap; arrays, objects, references, and resources remain unimplemented.

The following parts of this design remain: accounting for Pest/parser allocations and allocator-rounded/committed bytes; ownership-aware runtime value types and `trace_edges` implementations; wiring finalizer work to executor callbacks and exception handling; request/isolate lifecycle integration; allocation-failure injection; resource accounting; and GC timing/threshold instrumentation. Do not treat the present heap as complete PHP memory-limit behavior.

### 4.1 Layering

```text
Ownership / destruction / cycle GC
          -> typed object heap + region arenas
          -> allocation budget + accounting
          -> System or experimental allocator backend
          -> OS
```

Start with the system allocator and ordinary safe Rust storage where possible. Use typed/slab storage only for profiled high-frequency allocation classes. Compare System, mimalloc and jemalloc using the identical PXP heap and ownership implementation. ZendMM is primarily an external PHP baseline; porting it as a PXP backend would be a separate experiment. Global allocator substitution alone cannot provide per-isolate accounting or request cleanup.

### 4.2 Lifetime domains

| Domain | Ownership / release |
| --- | --- |
| Compiler scratch | Arena/checkpoint; bulk release for data without required finalization |
| VM frame | Contiguous slots; release initialized owning slots on return/unwind |
| Isolate heap | Non-moving typed objects; RC plus cycle collection |
| Request/task | Scoped execution state; bulk reclaim only when no live outward references and finalizers are handled |
| Persistent isolate | Explicit roots and normal RC/GC |
| Shared code/metadata | Immutable artifacts with bounded cache lifetime |
| Native resources | Explicit host ownership and finalization contract |

Do not treat a fiber as an ownership region for arbitrary PHP objects: fibers can share references. Never promote an already-observable object by copying its identity or invalidating aliases. Escape-capable values go into appropriate heap storage at creation; later optimization may stack-allocate proven nonescaping objects. Arena reset must not skip required destructors.

### 4.3 Memory budgets and OOM

Measure requested live bytes, rounded/allocated bytes where available, reserved and committed bytes, allocator retention, peak and per-domain usage. Distinguish these from process RSS/PSS. Account for object storage, array/string growth, frame storage, compiler work, GC worklists and code cache under explicit budgets; define external resource accounting and shared-cache attribution separately. Match PHP memory_limit behavior where targeted; separate a stricter host budget from the compatibility budget.

Use fallible allocation paths (e.g. try_reserve where applicable), checked arithmetic and explicit reservation rollback. Do not assume catch_unwind catches Rust allocator exhaustion: ordinary infallible allocations may abort. Classify recoverable limit errors versus fatal host allocation failures. Reserve bounded emergency cleanup/diagnostic capacity, document shutdown semantics, and use process supervision for unrecoverable failures. Add allocation failure injection across growth and teardown paths. Never recursively allocate through a global allocator's accounting hooks.

### 4.4 GC and finalization

Implement RC plus synchronous candidate-based cycle collection using trial deletion as the first design. Define trace_edges for every collectable type: arrays, objects, reference cells, closures and other runtime containers. Include live frames, suspended fibers, globals, native handles, pending exceptions and temporary roots in ownership accounting. Model weak references separately; implement WeakMap conditional reachability consistent with the selected php-src baseline, not a generic weak-key map approximation.

Use an iterative worklist, not unbounded recursive graph traversal. Candidate buffering and adaptive collection thresholds must have memory bounds and observable statistics. Run collection at explicit safe runtime points. Track states for candidate/live/collecting/finalizing/finalized and define failure recovery. Distinguish graph discovery, finalizer execution and storage reclamation; do not free objects before the finalization/resurrection protocol completes. No double destruction; PHP allows destructors to resurrect objects and does not run the same destructor again. Specify behavior for nested calls, exceptions, new allocations and collection requested during finalization. Do not hold mutable Rust borrows over user code. Include fiber-specific finalization behavior if targeting PHP 8.4+.

Initially allow synchronous pauses; report traversal and destructor times separately. Introduce incremental cycle discovery only after proving write-barrier and candidate-state invariants, including between interpreter/JIT/native mutations. A bounded collector slice does not bound arbitrary user destructor execution. Do not introduce concurrent collection, moving GC or global atomic RC without a new design and benchmark evidence.
