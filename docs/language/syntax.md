# PHP-style syntax subset

PXP uses PHP 8.5 as a syntax reference for its first executable slice. The
grammar in [`pxp.pest`](../../engine/language/syntax/grammar/pxp.pest) and its
included grammar files accept a bounded subset: scalar expressions, variables,
assignment, `echo`, braced `if`/`elseif`/`else`, `while`, `for`, `break`, and
`continue`. The parser is not a complete PHP grammar, and the implementation
does not claim PHP 8.5 compatibility.

The current executable subset and its behavioral decisions are recorded in
[semantics](semantics.md). Unsupported constructs fail during parsing or
execution; they are not silently ignored. Arrays and `foreach`, `switch`,
functions, `include`/`require`, namespaces, and PHP alternative control-flow
syntax are outside the first slice.
