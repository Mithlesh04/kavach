# habits/swift

What people used to Swift write in Kavach. Each `misuse` case is refused with the code spec [13.6](../../../../docs/spec/13-ai-tooling.md#136-errors-that-carry-their-fix) gives it, and its `Fix:` is the Kavach way. Each `recipes` case is a common Swift snippet, written in Kavach.

Swift's `let` is Kavach's `const`, and Swift's `var` is Kavach's `let`. Optionals (`String?`), `if let`, `??`, `?.`, value types and named arguments work much as in Swift.

| Case | Category | Check | About |
|---|---|---|---|
| [misuse-habits.cases.toml](misuse-habits.cases.toml) | misuse | negative, 5 rows | `var`, `nil`, `.isEmpty`, `uppercased()`, `Double` |
| [misuse-backslash-parentheses-in-quotes](misuse-backslash-parentheses-in-quotes.kav) | misuse | warning | `"\(name)"` in quotes prints as written, with a warning |
| [misuse-triple-quotes](misuse-triple-quotes.kav) | misuse | negative | Text over lines in `"""` |
| [recipes-if-let-and-default](recipes-if-let-and-default.kav) | recipes | positive | `if let` and `??` on a dict read |
| [recipes-enum-to-union](recipes-enum-to-union.kav) | recipes | positive | An enum with associated values and a `switch` become a union and a `match` |
| [conformance: triple-quotes-are-not-kavach](../../../conformance/01-basics/triple-quotes-are-not-kavach.kav) | misuse | conformance | `"""` holding JSON |
| [conformance: var-is-not-kavach](../../../conformance/01-basics/var-is-not-kavach.kav) | misuse | conformance | `var count = 0` |
