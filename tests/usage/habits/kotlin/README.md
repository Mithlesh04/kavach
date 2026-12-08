# habits/kotlin

What people used to Kotlin write in Kavach. Each `misuse` case is refused with the code spec [13.6](../../../../docs/spec/13-ai-tooling.md#136-errors-that-carry-their-fix) gives it, and its `Fix:` is the Kavach way. Each `recipes` case is a common Kotlin snippet, written in Kavach.

Kotlin's `val` is Kavach's `const`, and its `var` is Kavach's `let`. `?.`, `if` as an expression, lambdas and named arguments work much as in Kotlin; `?:` is `??`.

| Case | Category | Check | About |
|---|---|---|---|
| [misuse-habits.cases.toml](misuse-habits.cases.toml) | misuse | negative, 8 rows | `println`, `.size`, `!= null`, `var`, `Long`, `uppercase()`, `take`, `listOf` |
| [misuse-dollar-name-in-quotes](misuse-dollar-name-in-quotes.kav) | misuse | warning | `"$name"` in quotes prints as written, with a warning |
| [recipes-when-to-match](recipes-when-to-match.kav) | recipes | positive | `when` with ranges becomes `match` with range patterns |
| [recipes-safe-call-and-elvis](recipes-safe-call-and-elvis.kav) | recipes | positive | `a?.b ?: "default"` becomes `a?.b ?? "default"` |
| [conformance: triple-quotes-are-not-kavach](../../../conformance/01-basics/triple-quotes-are-not-kavach.kav) | misuse | conformance | `"""` raw strings: already a conformance test, linked, not copied |
| [conformance: var-is-not-kavach](../../../conformance/01-basics/var-is-not-kavach.kav) | misuse | conformance | `var count = 0` |
