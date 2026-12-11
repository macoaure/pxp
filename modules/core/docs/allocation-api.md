# Allocation API and macros

Source: `Zend/zend_alloc.h`

## Public surface

The normal request allocation family is:

```text
emalloc       allocate
ecalloc       allocate and zero
erealloc      resize
efree         release
safe_emalloc  checked count × size + offset allocation
```

There are recoverable/fallible variants and specialized small/large/huge
entry points. When the requested size is a compile-time constant, macros can
select a specialized bin function instead of the generic allocator.

## Persistent memory

`pemalloc`, `pecalloc`, `perealloc`, and `pefree` choose between persistent
system allocation and request-managed allocation. The persistent bit is also
used by arrays and opcache data to select the matching free operation.

This distinction matters: request memory can be reclaimed with the request
heap, while persistent memory must survive request shutdown and be explicitly
released at process/module shutdown.

## Safety behavior

The `safe_*` functions check arithmetic overflow before allocating. Allocation
functions can report an unrecoverable out-of-memory condition or use fallible
paths where callers handle failure.

## pxp implication

Do not expose raw allocator details to every runtime module. Provide one small
allocator interface, preserve checked-size helpers, and make request versus
persistent lifetime explicit in the type or API.

References: `Zend/zend_alloc.h:82-91`, specialized macros at `:97-177`, and
persistent selectors at `:204-229`.
