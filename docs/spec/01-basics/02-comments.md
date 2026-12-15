# 1.2 Comments

```kavach
// A line comment.

/* A block comment, which may run
   over several lines. */

/// A doc comment. It describes the declaration below it.
/// Editors show it on hover, and `ask<T>` uses it to describe fields to the AI model.
fn area(width: Float, height: Float) -> Float { width * height }
```

- A block comment may hold others: `/* old code /* with a comment */ */` is one comment, so code that has comments can be put aside whole.
- It may sit inside a line, between any two tokens: `print(a + /* the tax */ 2)`. A line break inside it doesn't end the statement.
- A `/*` that is never closed with `*/` is an error.
- Doc comments are only `///`.
- `#` starts no comment: `# note` is a compile error that shows `// note`.
- `//` doesn't divide, as it does in Python: `const half = total // 2` keeps `total`. A comment right after a value, at most one space away, that is only a number or the name of a value there gets a warning that shows the division, `total / 2`. A note says more than that: `// 2 cups`.
