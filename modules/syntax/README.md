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
| `literals.pest` | Signed decimal integers and quoted strings |
| `expressions.pest` | Variables, assignment expressions, arithmetic, and comparisons |
| `statements.pest` | Echo, returns, assignments, and loop-control statements |
| `control.pest` | `if`, `else if`, `else`, and `switch` clauses |
| `loops.pest` | `while`, `do while`, `for`, and `foreach` |
| `functions.pest` | Function declarations and blocks |
| `program.pest` | Top-level source boundaries |

`parser.rs` composes these fragments through multiple Pest `#[grammar]`
attributes. This keeps grammar ownership local to a language concern while
still producing one generated `Rule` enum and parser.

## Public contract

`pxp_syntax::parse` parses the grammar and returns raw Pest pairs. It also
rejects integer literals outside the runtime's signed `i64` range. For the
currently executable subset, `pxp_syntax::parse_program` lowers those pairs to
the public AST and returns `ParseProgramError::UnsupportedSyntax` for grammar
constructs the AST cannot represent.

The supported shape is intentionally small:

```text
function name() {
    return 1 + (2 + 3);
}
```

The AST entry point also supports top-level `echo` statements with quoted
strings. Function declarations without parameters, return statements, integer
literals, addition, and parenthesized expressions remain supported. The raw
Pest API remains available for the broader syntactic grammar, including the
control-flow and variable rules listed above.

The parser currently accepts empty programs and empty function blocks because
those policies belong to later semantic validation, not lexical recognition.
The new control-flow rules are also syntactic only: they do not verify that a
`break` is inside a loop, that a `case` is reachable, or that variables have
been declared.
