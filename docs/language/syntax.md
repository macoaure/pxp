# PXP syntax

The draft grammar lives in [`../../app/language/syntax/pxp.pest`](../../app/language/syntax/pxp.pest).
That file is the syntax source of truth; Rust code integrates the generated parser
and will convert its output into PXP syntax-tree values.

The grammar currently covers module headers, imports, functions, blocks,
variables, calls, literals, and basic expressions. These rules are an initial
proposal and may change as the language is designed.
