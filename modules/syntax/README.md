# `pxp-syntax`

This module defines the first source-language subset for PXP. It deliberately
separates lexical concerns, expressions, statements, functions, and the program
entry rule so new syntax can be added without turning one grammar file into a
monolith.

## Grammar layout

| File | Responsibility |
| --- | --- |
| `whitespace.pest` | Spaces, line endings, and comments |
| `identifiers.pest` | Function and identifier names |
| `literals.pest` | Signed decimal integer tokens |
| `expressions.pest` | Variables, assignment expressions, arithmetic, and comparisons |
| `statements.pest` | Returns, assignments, and loop-control statements |
| `control.pest` | `if`, `else if`, `else`, and `switch` clauses |
| `loops.pest` | `while`, `do while`, `for`, and `foreach` |
| `functions.pest` | Function declarations and blocks |
| `program.pest` | Top-level source boundaries |

`parser.rs` composes these fragments through multiple Pest `#[grammar]`
attributes. This keeps grammar ownership local to a language concern while
still producing one generated `Rule` enum and parser.

## Public contract

`pxp_syntax::parse` parses the initial subset and returns Pest pairs. It also
rejects integer literals outside the runtime's signed `i64` range. It does not
lower pairs into the existing AST yet; that is a separate compiler seam so the
grammar can evolve without coupling parsing to AST construction.

The supported shape is intentionally small:

```text
function name() {
    if ($value > 0) {
        return 1 + (2 + 3);
    }
    return 0;
}
```

The parser currently accepts empty programs and empty function blocks because
those policies belong to later semantic validation, not lexical recognition.
The new control-flow rules are also syntactic only: they do not verify that a
`break` is inside a loop, that a `case` is reachable, or that variables have
been declared.
