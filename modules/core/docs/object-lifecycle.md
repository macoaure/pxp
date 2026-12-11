# Object lifecycle

Sources: `Zend/zend_objects.c`, `Zend/zend_objects_API.c`, and
`Zend/zend_object_handlers.c`

## Creation

`zend_object_std_init()` starts an object with refcount one, object type info,
class entry, handlers, and optional dynamic properties. It also inserts the
object into `EG(objects_store)`, which assigns a numeric handle.

## Destruction layers

Object cleanup is intentionally split:

1. The class destructor (`__destruct`) runs through the object handler.
2. The standard object destructor releases dynamic and declared properties.
3. The object storage is removed from the object store and returned to the
   allocator.

The object store keeps pointer buckets indexed by handles and reuses freed
handles through a free list. During shutdown, reuse is disabled so newly
created objects are still seen by the destructor pass.

Objects expose their properties to cycle collection through `get_gc`. Weak
references and lazy-object state add special lifecycle flags.

## pxp implication

Object identity, destructor execution, property cleanup, and raw allocation
should be separate operations. Destructor calls must be protected against
re-entrancy because user code can create references while destruction is in
progress.

References: initialization and standard destruction at `Zend/zend_objects.c:20-113`,
store insertion at `Zend/zend_objects_API.c:139`, and deletion at `:159`.
