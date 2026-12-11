# Array and hash-table storage

Source: `Zend/zend_hash.c` (with layout/API in `Zend/zend_hash.h`)

## Layout

PHP arrays are `HashTable`/`zend_array` values with a refcounted header. Their
storage contains either:

- packed `zval` entries for dense integer keys, or
- hash indexes plus `Bucket` entries containing a `zval`, hash, and optional
  string key.

The table stores both used slots and live element counts. Deletions can leave
holes, while growth reallocates the data area and rebuilds the index mask.

## Ownership

Each table has an element destructor, commonly `ZVAL_PTR_DTOR`, so removing or
destroying an entry releases its referenced value. The table's persistent flag
selects `pemalloc`/`pefree` instead of request allocation.

The table itself is collectable and participates in the cycle collector. Its
child zvals are the graph edges the collector scans.

## pxp implication

The array module needs two concerns kept visible: efficient keyed storage and
value edge management. A Rust map alone does not encode PHP's packed-array
behavior, insertion order, aliasing, or child destruction semantics.

References: table allocation/growth at `Zend/zend_hash.c:122-249`, initialization
at `:313-320`, growth at `:389-583`, and mutation at `:977-1195`.
