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

- **Tabs in the indentation of text over lines (1.7):** today a tab and a space each count as one character when the common indentation is found, so a file that mixes them may keep or remove the wrong amount. Refusing a mix, counting a tab as four spaces, or allowing only spaces are the options.
- **The same place twice in a tuple assignment (1.14):** `(a, a) = (1, 2)` sets `a` to 1, then to 2, as in Python. A compile error may be clearer.
- **Throwing a value away in a tuple assignment (1.14):** `(a, _) = pair()` is not allowed today, as `_` is not a place. Allowing it, as `const (a, _) = pair()` does, is an option.
- **List patterns in `match`:** there a pattern would test the length (`[a, b]` only for two items), unlike `const`, which never fails. Wanted, but the two meanings must not be confused.
- **A module constant that holds a `Shared` (1.13, 6.2):** the interpreter keeps one value, so `const hits = Shared(0)` is one cell that every function changes; native code makes a new one at each read, so a change is lost. One cell for the whole program in native code, or a compile error for such a constant, are the options.

Decisions are recorded in [0013](../../decisions/0013-core-language-decisions.md).
