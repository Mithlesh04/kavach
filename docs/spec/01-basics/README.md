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
| 1.15 Which names you may reuse | [15-reusing-names.md](15-reusing-names.md) |
| 1.16 Tags (experimental) | [16-tags.md](16-tags.md) |

## Open questions

- **Throwing a value away in a tuple assignment (1.14):** `(a, _) = pair()` is not allowed today, as `_` is not a place. Allowing it, as `const (a, _) = pair()` does, is an option.
- **A field named like a keyword (1.6, 1.15):** data from the web often has a key `type`, and no record field can be called `type`, so `json.decode` can't read it into a record. Such a key is read from a `Json` value: `j["type"]` (2.12). Proposed, not decided: a keyword may name a field, where a name can only be a field's ([decision 0288](../../decisions/0288-names-you-may-reuse.md)).
- **What to write instead, from a package (1.16):** `className` has no near name, so the message can't offer `class`. A package could list such names on its function, or Kavach could know React's few. Not needed for the first version.
- **Tags, not built yet (1.16):** the language server's colours for tags, attributes and text (VS Code's patterns only guess), closing tags typed for you, completion of elements and their attributes, renaming a component in both its tags, and a fix that adds an unknown tag's name to the `use` line.
- **List patterns in `match`:** there a pattern would test the length (`[a, b]` only for two items), unlike `const`, which never fails. Wanted, but the two meanings must not be confused.

Decisions are recorded in [0013](../../decisions/0013-core-language-decisions.md).
