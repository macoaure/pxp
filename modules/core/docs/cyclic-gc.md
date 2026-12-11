# Cyclic garbage collection

Source: `Zend/zend_gc.c`

## Why it exists

Reference counting immediately frees acyclic values, but cannot reclaim a
cycle whose members keep one another's counts above zero. PHP therefore adds a
cycle collector for collectable arrays, objects, and references.

## Root-buffer algorithm

1. A mutation that may create garbage adds a possible root to the root buffer.
2. The root is colored **purple**.
3. `gc_mark_grey()` traverses child values, temporarily decrementing counts
   and coloring visited nodes **grey**.
4. `gc_scan()` restores reachable nodes to **black** and colors unreachable
   candidates **white**.
5. White nodes are destroyed and their storage is freed.
6. Destructors can create new references, so collection can be rerun.

Objects provide children through their `get_gc` handler. The collector uses a
threshold and a growable root buffer rather than tracing the entire heap on
every mutation.

## Important distinction

`zend_gc_collect_cycles()` collects unreachable PHP value graphs. In contrast,
`zend_mm_gc()` only releases unused pages in the raw allocator.

## pxp implication

The value model needs a way to enumerate collectable children. Refcount
updates and cycle-collector state should be separate from raw allocation.

References: color/flow comments at `Zend/zend_gc.c:20`, root insertion at
`:759`, marking at `:1064`, scanning at `:1430`, and collection at `:2028`.
