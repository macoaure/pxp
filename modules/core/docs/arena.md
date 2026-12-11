# Arena allocation

Source: `Zend/zend_arena.h`

## Model

The normal arena is a linked list of bump-allocation regions:

- `zend_arena_create()` allocates the first region.
- `zend_arena_alloc()` aligns the request and advances `ptr`.
- A full region creates a new region linked through `prev`.
- `zend_arena_checkpoint()` records the current cursor.
- `zend_arena_release()` rolls back to a checkpoint and frees newer regions.
- `zend_arena_destroy()` frees every region.

There is no per-allocation free in the normal path. This makes arenas useful
for temporary compiler/parser data whose lifetime is naturally a whole phase or
checkpoint interval.

With `ZEND_TRACK_ARENA_ALLOC`, PHP switches to individually allocated tracked
objects so ASan/Valgrind can observe each allocation; release then frees every
tracked pointer up to the checkpoint.

## pxp implication

An arena should be a separate short-lived allocation strategy, not the general
runtime heap. It is a good fit for lexer/parser/compiler temporaries, but PHP
values that escape the phase need another ownership model.

References: `Zend/zend_arena.h:26-119` and the tracked diagnostic variant at
`:121-218`.
