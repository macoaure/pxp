# Core memory research

This directory documents the memory-related parts of the checked-out PHP
runtime before pxp implements its own design.

Source snapshot: `var/tmp/php-src` at commit `d4234d33b28`.

## Topics

| Topic | PHP source | pxp document |
| --- | --- | --- |
| Allocator implementation | `Zend/zend_alloc.c` | [allocator.md](docs/allocator.md) |
| Allocation API and macros | `Zend/zend_alloc.h` | [allocation-api.md](docs/allocation-api.md) |
| Cyclic garbage collection | `Zend/zend_gc.c` | [cyclic-gc.md](docs/cyclic-gc.md) |
| Values and refcounting | `Zend/zend_types.h` | [value-types.md](docs/value-types.md) |
| Arena allocation | `Zend/zend_arena.h` | [arena.md](docs/arena.md) |
| Arrays and hash tables | `Zend/zend_hash.c` | [hash-tables.md](docs/hash-tables.md) |
| Object lifecycle | `Zend/zend_objects.c` | [object-lifecycle.md](docs/object-lifecycle.md) |
| VM execution memory | `Zend/zend_execute.c` | [execution-memory.md](docs/execution-memory.md) |
| Shared and persistent memory | `ext/opcache/` | [opcache-memory.md](docs/opcache-memory.md) |

## Implementation plan

The evaluated Rust architecture and staged implementation plan are in
[implementation-plan.md](docs/implementation-plan.md).

## Working conclusion

PHP separates raw allocation, value ownership, cycle collection, object
storage, temporary arenas, VM frames, and persistent/shared memory. pxp should
keep those as separate modules instead of creating one type that owns every
kind of memory.

These are research documents, not implementation decisions. Any proposed pxp
interface must be agreed after the value representation is designed.
