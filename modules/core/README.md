# Core memory model

This document records how the checked-out `php-src` manages memory and what
that means for the future `pxp` core module. It is analysis only; no memory
manager has been implemented yet.

Source snapshot analysed:

- Repository: `var/tmp/php-src`
- Commit: `d4234d33b283bb2c8fb0c3ac17fdbf37cf90c278`
- Branch: `master`

## The four layers

PHP does not use one mechanism for all memory concerns:

```text
OS memory
└── Zend memory manager (zend_mm_heap)
    ├── raw allocations: emalloc / efree / erealloc
    ├── refcounted values: strings, arrays, objects, references
    ├── cycle collector: arrays and objects that form cycles
    └── object store: handles, destructors, and object storage
```

These layers should remain separate in pxp. The allocator owns bytes; it does
not decide whether a PHP value is still reachable.

## 1. Zend memory allocator

`Zend/zend_alloc.c` and `Zend/zend_alloc.h` implement `zend_mm_heap`.

- Small allocations use predefined size bins inside runs.
- Large allocations use pages inside aligned chunks.
- Huge allocations use a separate path, normally backed by `mmap()`.
- The public interface is familiar C allocation: `emalloc`, `ecalloc`,
  `erealloc`, and `efree`.
- The heap tracks current and peak usage, limits, out-of-memory state, and can
  use custom storage handlers.
- `zend_mm_gc()` releases unused allocator pages. This is allocator cleanup,
  not PHP object cycle collection.
- `pemalloc` and related functions select between request-managed allocation
  and persistent `malloc` storage.

Useful references:

- `Zend/zend_alloc.c:24` — allocator design and small/large/huge categories.
- `Zend/zend_alloc.h:82` — allocation API.
- `Zend/zend_alloc.h:293` — heap lifecycle and custom heap interface.
- `Zend/zend_alloc.c:2387` — allocator page cleanup.
- `Zend/zend_alloc.c:3388` — memory accounting.

## 2. Refcounted values

Refcounting is stored in the header shared by heap values:

```text
zend_refcounted_h
├── refcount: u32
└── type_info: type + flags + GC metadata
```

Strings, arrays, objects, resources, references, and AST references embed this
header in their own structures. A `zval` carries the value type and flags that
say whether its payload is refcounted and/or cycle-collectable.

- `GC_ADDREF` increments the count.
- `GC_DELREF` decrements it.
- A decrement to zero runs the value destructor.
- A decrement that leaves a possible cycle calls `gc_possible_root` for
  collectable values.
- Strings are refcounted but not cycle-collectable.
- Arrays, objects, and references are collectable because they can refer to
  other collectable values.

Useful references:

- `Zend/zend_types.h:368` — refcounted header.
- `Zend/zend_types.h:379` — string layout.
- `Zend/zend_types.h:394` — array layout.
- `Zend/zend_types.h:600` — object layout.
- `Zend/zend_types.h:818` — refcount operations.
- `Zend/zend_types.h:874` — decrement/destructor macros.
- `Zend/zend_types.h:913` — refcounted and collectable type flags.

## 3. Cycle collection

Reference counting alone cannot free a cycle such as `a -> b -> a`. Zend uses
a Bacon/Rajan-style cycle collector for possible roots.

1. Mutations that may create garbage add an array or object to the root buffer.
2. The candidate is colored **purple**.
3. `gc_mark_grey` traverses child values and temporarily decrements their
   reference counts, coloring visited nodes **grey**.
4. `gc_scan` restores live subgraphs to **black**; nodes with no outside
   references become **white**.
5. White nodes are destroyed and their allocator storage is freed.
6. Destructors can create new references, so Zend may rerun collection.

The collector exposes enable/protect/status operations and maintains a growable
root buffer with a threshold. It asks objects for their graph through the
object handler `get_gc` callback, rather than assuming every object has the
same fields.

Useful references:

- `Zend/zend_gc.c:20` — color meanings and collection flow.
- `Zend/zend_gc.h:45` — public collector interface.
- `Zend/zend_gc.c:759` — possible-root insertion.
- `Zend/zend_gc.c:1064` — grey marking.
- `Zend/zend_gc.c:1280` — root marking.
- `Zend/zend_gc.c:1430` — grey/white scanning.
- `Zend/zend_gc.c:2028` — complete collection run.

## 4. Object store and destruction

Objects have both a refcount and an executor-owned handle in
`EG(objects_store)`.

- The store keeps an array of object pointers indexed by handles.
- Freed handles are kept on a free list and can be reused.
- Object destruction and object storage cleanup are separate steps.
- Destructors may run while references are temporarily held to prevent
  re-entrant destruction.
- Shutdown first calls destructors, then frees object storage, then destroys
  the store.

Useful references:

- `Zend/zend_objects_API.c:27` — store initialization.
- `Zend/zend_objects_API.c:139` — handle allocation and reuse.
- `Zend/zend_objects_API.c:159` — object deletion.
- `Zend/zend_execute_API.c:251` — shutdown destructor pass.
- `Zend/zend_execute_API.c:449` — object storage cleanup.

## Consequences for pxp

The first core design should model these as separate interfaces:

1. **Allocator** — owns raw memory and accounting.
2. **Value header** — stores type, flags, and ownership count.
3. **Value destructor** — releases nested values when a count reaches zero.
4. **Cycle collector** — discovers and destroys unreachable cycles.
5. **Object store** — maps stable runtime handles to objects and coordinates
   destructor ordering.

The important constraint is that `release` or `free` cannot be the only public
ownership operation: cycle detection needs graph traversal, and objects need a
way to expose their children to the collector.

## Deliberate non-goals for the first implementation

- Do not copy Zend's allocator internals before measuring a pxp workload.
- Do not combine raw allocation, refcounting, and cycle collection in one type.
- Do not assume Rust ownership alone models PHP aliases and cycles.
- Do not add a generational handle scheme until the object-store interface is
  defined.

The next design decision is the value representation and its child-traversal
interface. The allocator can then be selected behind it rather than driving
the value model.
