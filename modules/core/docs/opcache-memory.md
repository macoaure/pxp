# OPcache shared and persistent memory

Source directory: `ext/opcache/`

## Purpose

OPcache keeps compiled PHP structures beyond one request and can place them in
shared memory so multiple worker processes can read the same compiled data.
This is a cache lifetime, not ordinary request allocation.

## Persistence process

`zend_persist.c` walks compiled structures and creates persistent copies of
strings, class entries, op arrays, constants, and related tables. Pointer
translation tables repair internal pointers while the copy is being built.

`zend_shared_alloc.c` owns the shared-memory arena and its platform backends.
`ZendAccelerator.c` coordinates cache lookup, compilation, persistence, locking,
read access, invalidation, and restart.

## Concurrency and lifetime

- Writers take the shared-memory write lock while installing or discarding a
  script.
- Requests acquire a shared-memory read lock before using cached structures.
- Shared memory is protected while readers use it and unlocked before request
  shutdown.
- Persistent structures cannot point at ordinary request memory.
- Cache restart/invalidation must happen after readers stop using old data.

## pxp implication

OPcache-like persistence should be a later module. First define a relocatable
or serializable compiled representation; do not persist raw Rust pointers or
make request-owned values visible to shared storage.

References: shared allocator startup at
`ext/opcache/ZendAccelerator.c:3714`, script persistence at
`ext/opcache/zend_persist.c:85`, and shared-memory installation around
`ext/opcache/ZendAccelerator.c:1742-1868`.
