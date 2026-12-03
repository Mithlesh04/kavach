# 1.1 Source files

- Source files are UTF-8 text with the extension `.kav`. A byte order mark (U+FEFF), which some Windows editors put at a file's start, counts as a space.
- A statement ends at the end of a line. There are no semicolons.
- A statement continues on the next line when the line ends with an operator, `,`, `(`, `[` or `{`, or when the next line starts with `.` (method chains).
- Inside `( … )` and `[ … ]`, line breaks never end a statement. Inside `{ … }` they do, even when the braces are inside parentheses (a lambda body in a call).
- `<`, `>`, `>>` and `?` don't continue a line, because they also close types: `const names: Set<String>` and `const age: Int?` end where the line ends.

```kavach
const total = orders
    .filter(.status == Status.Paid)
    .sum(.amount)
```
