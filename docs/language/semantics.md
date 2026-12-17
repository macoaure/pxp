# PHP and PXP semantics

PXP uses PHP 8.5 as the syntax reference for its first executable slice. This
is not a claim of PHP 8.5 compatibility. The implementation supports only the
bounded subset below; all other syntax and behavior remain unsupported until
specified and tested.

## Phase 1 contract

| Feature | Phase 1 behavior |
| --- | --- |
| Source | Optional `<?php` opening and `?>` closing tags; braced statements only. |
| Values | `null`, booleans, signed 64-bit integers, IEEE-754 floats, and strings. |
| Variables | Assignment binds a value in the current program execution. Reading an unassigned variable is an error. |
| Arithmetic | Arithmetic operands must be integers or floats. Integer operations use checked arithmetic and promote overflow to float. Division by zero is an error; integer division returns an integer only when exact. `%` converts numeric operands to integers and errors only for zero divisor. |
| Comparisons | Strict equality compares type and value. Loose equality and ordering are defined only for operands of the same scalar type; mixed-type comparisons are unsupported and error. |
| Truthiness | `null`, `false`, numeric zero, `0.0`, `""`, and `"0"` are false; other supported scalar values are true. |
| Logical operators | `&&` and `||` short-circuit left-to-right and return booleans. `!` returns a boolean. |
| Assignment | The right-hand side is evaluated before updating the variable; assignment evaluates to the assigned value. Compound assignment and increment/decrement are unsupported. |
| `echo` | Expressions are evaluated left-to-right and emitted in order without separators or implicit newline. `null` and `false` emit an empty string; `true` emits `1`; numbers use their runtime display; strings emit as-is. |
| `if` | `if`/`elseif` conditions are checked in source order; only the first matching branch executes, otherwise `else` executes when present. |
| `while` | Condition is evaluated before each iteration. |
| `for` | Initialization runs once; condition runs before each iteration; increment runs after each completed iteration. An omitted condition is true. Expression lists run left-to-right. |
| `break` / `continue` | Affect the innermost enclosing supported loop. Numeric nesting levels and `switch` interaction are unsupported. |
| Errors | Invalid or unsupported constructs fail explicitly. Undefined variables are errors; warning recovery and PHP diagnostics are not implemented. |

Strings in this slice are quoted and non-interpolated; unescaped `$` in a
double-quoted string is rejected. Escaped quote and backslash characters (and
escaped `$` in double-quoted strings) are decoded; other PHP string escape
forms are not implemented. Runtime errors currently identify the failing construct in text,
but do not yet carry a source span.

The syntax and behavior choices above are a PXP subset contract, not a promise
that every PHP 8.5 edge case behaves identically. Where details are not listed,
the behavior is unsupported rather than inferred from full PHP compatibility.

## Feature status

| Feature | Status | Deferred behavior |
| --- | --- | --- |
| Numeric arithmetic expressions | Implemented | Full PHP coercions and all numeric edge cases. |
| Program statements and output | Implemented | HTML outside PHP tags, output buffering, warning/error compatibility. Use `pxp --run <file>` to execute a file. |
| Scalar variables and assignment | Implemented | References, globals, scope rules, compound assignment, increment/decrement. |
| Scalar comparison and truthiness | Implemented | PHP's full mixed-type comparison/coercion matrix. |
| `if` / `elseif` / `else` | Implemented | Alternative colon syntax. |
| `while`, `for`, `break`, `continue` | Implemented | `do-while`, alternative syntax, numeric break levels, execution timeout policy. |
| Arrays / `foreach` | Unsupported | Ordered arrays, key coercion, by-reference iteration. |
| `switch` | Unsupported | Loose comparison and fall-through semantics. |
| Functions, `include` / `require`, namespaces | Unsupported | Function calls, file loading, include scope, name resolution/imports. |

Each implemented feature must have engine-level examples and regression tests.
The current coverage is in [`runtime_expression.rs`](../../tests/runtime_expression.rs)
and [`syntax_tree.rs`](../../tests/syntax_tree.rs); the first exercises program
output, operators, branches, loops, and explicit failures, while the second
covers expression and statement parsing.
The PHP reference version and invocation should be pinned before differential
compatibility claims are made.
