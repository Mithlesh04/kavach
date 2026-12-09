# 1. Basics

Each section is a file of its own: new sections go at the end, with the next number.

| Section | File |
|---|---|
| 1.1 Source files | [01-source-files.md](01-source-files.md) |
| 1.2 Comments | [02-comments.md](02-comments.md) |
| 1.3 Entry point | [03-entry-point.md](03-entry-point.md) |
| 1.4 Variables | [04-variables.md](04-variables.md) |
| 1.5 Names | [05-names.md](05-names.md) |
| 1.6 Keywords | [06-keywords.md](06-keywords.md) |
| 1.7 Literals | [07-literals.md](07-literals.md) |
| 1.8 Operators | [08-operators.md](08-operators.md) |
| 1.9 Blocks are expressions | [09-blocks-are-expressions.md](09-blocks-are-expressions.md) |
| 1.10 Printing | [10-printing.md](10-printing.md) |
| 1.11 How values are printed | [11-how-values-are-printed.md](11-how-values-are-printed.md) |
| 1.12 Destructuring | [12-destructuring.md](12-destructuring.md) |
| 1.13 Module constants | [13-module-constants.md](13-module-constants.md) |
| 1.14 Tuple assignment | [14-tuple-assignment.md](14-tuple-assignment.md) |

## Open questions

- **The same place twice in a tuple assignment (1.14):** `(a, a) = (1, 2)` sets `a` to 1, then to 2, as in Python. A compile error may be clearer.
- **Throwing a value away in a tuple assignment (1.14):** `(a, _) = pair()` is not allowed today, as `_` is not a place. Allowing it, as `const (a, _) = pair()` does, is an option.
- **A chained comparison that reads as a generic call (1.8, 2.9):** `x < y > (z)` is parsed as the call `x<y>(z)` with a type argument, so with `x: Int` it is the error "`x` is an `Int`, not a function", though chained comparisons take any mix of operators (decision 0040). Either the parser falls back to a comparison when `x` is not a generic function, or the spec says to write `(x < y) and (y > z)`. Found by `kavach-fuzz` (2026-12-10).
- **List patterns in `match`:** there a pattern would test the length (`[a, b]` only for two items), unlike `const`, which never fails. Wanted, but the two meanings must not be confused.

Decisions are recorded in [0013](../../decisions/0013-core-language-decisions.md).
