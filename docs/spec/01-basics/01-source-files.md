# 1.1 Source files

- Source files are UTF-8 text with the extension `.kav`. A byte order mark (U+FEFF), which some Windows editors put at a file's start, counts as a space.
- A line may end with `\n` or with `\r\n`, as Windows editors write: `\r\n` is read as `\n`, so a file means the same either way, and text over lines (1.7) holds `\n`.
- Indentation may use spaces or tabs. `kavach fmt` (12.7) indents with 4 spaces a level, so a tab at the start of a line becomes spaces; text over lines (1.7), in backticks, is kept as written.
- A statement ends at the end of a line. There are no semicolons.
- A statement continues on the next line when the line ends with an operator, `,`, `(`, `[` or `{`, or when the next line starts with `.`, `?.` (method chains) or `|>` (1.8). A line that starts with `..` doesn't continue the one before. In a `type Name = …` declaration, a line that starts with `|` goes on with the union too (2.6); anywhere else it doesn't.
- A comment never ends a continued line: `// …` may follow the operator, and comment lines may stand between the lines of a chain.
- Inside `( … )` and `[ … ]`, line breaks never end a statement. Inside `{ … }` they do, even when the braces are inside parentheses (a lambda body in a call).
- A comma may follow the last argument, parameter, item or pattern between brackets, so each may be on a line of its own. The names of a `use m.{…}` (10.2) and of a pattern in braces (1.12) are such lists too. This holds for the one value of `ok(…)`, `err(…)` and `on cores(…)` too. The comma changes nothing; only `(x,)` is an error, as no tuple holds one item (2.3).
- `<`, `>`, `>>` and `?` don't continue a line, because they also close types: `const names: Set<String>` and `const age: Int?` end where the line ends.

```kavach
const total = orders
    .filter(.status == Status.Paid)   // only what came in
    // in euros
    .sum(.amount)
```

```kavach
const places = [
    "Berlin",
    "Lisbon",
]
```
