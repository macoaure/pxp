# Zval and reference-counted structures

Source: `Zend/zend_types.h`

## Shared header

Refcounted heap values begin with `zend_refcounted_h`:

```text
refcount: 32-bit count
type_info: value type, refcount flags, and GC metadata
```

`zend_string`, `zend_array`, `zend_object`, `zend_resource`, and
`zend_reference` embed this header. A `zval` stores a type and either an inline
scalar or a pointer to one of these structures.

## Ownership categories

- Strings are refcounted but not cycle-collectable.
- Arrays, objects, and references are refcounted and collectable.
- Scalars do not need heap destruction.
- Interned/immutable and persistent flags change when and how storage may be
  released.

`GC_ADDREF` increments ownership. `GC_DELREF` decrements it; zero invokes the
type destructor, while a still-live collectable value may enter the possible
root buffer.

## pxp implication

The central value representation must distinguish inline values from managed
heap values and must carry enough type information to run the correct
destructor. Rust ownership can enforce internal safety, but it does not remove
the need to model PHP aliases and cycles.

References: header layouts at `Zend/zend_types.h:368-418`, refcount helpers at
`:818-872`, and type flags at `:913-940`.
