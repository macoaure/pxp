# Zend allocator implementation

Source: `Zend/zend_alloc.c`

## Responsibility

`zend_alloc.c` owns raw heap storage and allocator bookkeeping. It does not
know whether a block contains a string, array, object, or VM value.

## Model

The allocator divides allocations into three paths:

- **Small** blocks use predefined bins inside runs.
- **Large** blocks use page ranges inside aligned chunks.
- **Huge** blocks use a separate OS-backed allocation path, normally `mmap()`.

Chunks are aligned so a pointer can be mapped back to its owning chunk. Chunk
metadata stores page maps, free-page information, and small-run information.
Free slots are kept in per-bin lists. `zend_mm_gc()` returns completely free
allocator pages/chunks; it is not the cyclic PHP garbage collector.

The heap also tracks current/peak usage, memory limits, out-of-memory state,
custom heap handlers, and optional debug allocation information.

## Lifecycle

`zend_mm_startup()` creates the process/request heap. Allocation uses the
current heap, and `zend_mm_shutdown()` releases it. Custom storage can replace
the chunk allocation callbacks without changing callers of `emalloc`.

## pxp implication

Start with an allocator interface that exposes raw allocation, reallocation,
free, accounting, and shutdown. Keep value destruction above this layer.

References: allocator design at `Zend/zend_alloc.c:24`, page cleanup at
`Zend/zend_alloc.c:2387`, shutdown at `Zend/zend_alloc.c:2730`.
