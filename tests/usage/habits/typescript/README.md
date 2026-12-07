# habits/typescript

What people used to TypeScript write in Kavach. Each `misuse` case is refused with the code spec [13.6](../../../../docs/spec/13-ai-tooling.md#136-errors-that-carry-their-fix) gives it, and its `Fix:` is the Kavach way. Each `recipes` case is a common TypeScript snippet, written in Kavach. The JavaScript habits ([javascript](../javascript/README.md)) apply too.

Types after a `:`, `interface`, optional fields (`city?: String`), generics and `Unknown` (TypeScript's `unknown`) work much as in TypeScript.

| Case | Category | Check | About |
|---|---|---|---|
| [misuse-habits.cases.toml](misuse-habits.cases.toml) | misuse | negative, 5 rows | `number`, `string`, `boolean`, `String \| null`, `.length` on text |
| [recipes-union-of-statuses](recipes-union-of-statuses.kav) | recipes | positive | A union of string literals and a `switch` become a union and a `match` |
| [recipes-generic-first-or](recipes-generic-first-or.kav) | recipes | positive | A generic function over `T[]` is one over `[T]` |
| [usage: record/without/misuse-typescript-omit](../../record/without/misuse-typescript-omit.kav) | misuse | usage | `Omit<User, "password">`: already a usage case, linked, not copied |
