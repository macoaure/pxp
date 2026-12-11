# VM execution memory

Source: `Zend/zend_execute.c` (with call-frame helpers in
`Zend/zend_execute_API.c`)

## VM stack

The executor uses pages for its VM stack. `zend_vm_stack_init()` creates the
first page, `zend_vm_stack_extend()` allocates another page when a call frame
does not fit, and stack destruction walks the linked pages. Page caches reduce
the cost of repeatedly creating and freeing call frames.

## Call frames

`zend_execute_data` represents an active call. It links to the previous frame
and provides the function, opcode position, return value, arguments, compiled
variables, symbol table, and runtime cache references. Call-frame cleanup must
release zvals held by locals, arguments, temporaries, and return paths.

Fibers have separate execution stacks and therefore separate lifetime concerns.
Unfinished calls also expose their zvals to the GC through a `get_gc` path.

## pxp implication

VM stack memory is temporary execution storage, not the long-lived value heap.
The first implementation should define frame ownership and temporary cleanup
before adding optimizations such as page caching.

References: stack initialization/extension at `Zend/zend_execute.c:191-258`,
frame setup at `:4459-4621`, and unfinished-call GC traversal at `:4672`.
