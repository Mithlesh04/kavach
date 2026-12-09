# stdlib/regex/

`std.regex`: regular expressions ([spec 14.8](../../docs/spec/14-standard-library/08-regex.md)). Compiling and matching are built into the runtime (`runtime/core/src/regex.rs`), as are `Regex` and its methods.

| File | Contents |
|---|---|
| `regex.kav` | `RegexError`, the union a pattern that isn't valid fails with: `BadPattern(at)` |
