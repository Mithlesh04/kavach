# habits/csharp

What people used to C# write in Kavach. Each `misuse` case is refused with the code spec [13.6](../../../../docs/spec/13-ai-tooling.md#136-errors-that-carry-their-fix) gives it, and its `Fix:` is the Kavach way. Each `recipes` case is a common C# snippet, written in Kavach.

`??`, `?.`, lambdas and interfaces work in Kavach much as in C#. Method names are `snake_case`, and LINQ's names are Kavach's list methods: `Where` is `filter`, `Select` is `map`.

| Case | Category | Check | About |
|---|---|---|---|
| [misuse-habits.cases.toml](misuse-habits.cases.toml) | misuse | negative, 5 rows | `var`, `null`, `.Count`, `ToUpper()`, `double` |
| [misuse-overload-for-a-default](misuse-overload-for-a-default.kav) | misuse | negative | A second method with one more parameter, fixed with a default argument |
| [recipes-linq-to-list-methods](recipes-linq-to-list-methods.kav) | recipes | positive | `Where(…).Sum(…)` becomes `filter(…).sum(…)` |
| [recipes-join-in-a-template](recipes-join-in-a-template.kav) | recipes | positive | `$"…{string.Join(", ", items)}"` becomes a template with `join` |
| [conformance: var-is-not-kavach](../../../conformance/01-basics/var-is-not-kavach.kav) | misuse | conformance | `var`: already a conformance test, linked, not copied |
| [usage: syntax/fn/misuse-two-functions-one-name](../../syntax/fn/misuse-two-functions-one-name.kav) | misuse | usage | Overloading, fixed with two names |
| [misuse-public-fn](misuse-public-fn.kav) | misuse | negative | A C# habit: `public` before a function is refused; Kavach marks what other modules see with `pub`, and the rest is private (Known-bug) |
