# list.is_empty

`xs.is_empty() -> Bool` is `true` when the list has no items ([2.2](../../../../docs/spec/02-types/02-collections.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-no-orders](basic-no-orders.kav) | basic | positive | an empty and a full list |
| n/a | forms | | it has one form: the method call |
| n/a | layout | | made by the tool from the other cases |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 6 rows | literal, variable, joined lists, filter result, slice, range |
| [types.matrix.toml](types.matrix.toml) | types | positive, matrix | every built-in value type, empty, one and many items |
| [nest-in-condition](nest-in-condition.kav) | nest | positive | inside `not` in an `if` |
| [chain-after-pop](chain-after-pop.kav) | chain | positive | after filter and map, and after pop |
| n/a | places | | a method call is an expression: nest and recipes show it in lambdas, loops and functions |
| [mix-with-features.cases.toml](mix-with-features.cases.toml) | mix | positive, 9 rows | a `while` with `pop` and `if let`, `match` guards, `?.` on a dict, an error function with `try`, a generic bound, tasks, a default argument, `require` and `ensure`, a module constant in a test block |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 6 rows | items that look empty are still items |
| [misuse-not-on-a-list](misuse-not-on-a-list.kav) | misuse | negative | `not queue` on a list is refused |
| n/a | fails | | it never fails while running |
| [recipes-show-the-next-task](recipes-show-the-next-task.kav) | recipes | positive | the next task, or nothing left |
| [recipes-cart-summary](recipes-cart-summary.kav) | recipes | positive | an empty cart said so, else its count and total |
| [recipes-search-with-nothing-found](recipes-search-with-nothing-found.kav) | recipes | positive | matches for a search, or nothing found |
| n/a | stages | | is_empty never fails, and gives the same answer at every stage |
| [conformance: list-first-last-and-get-of-nothing-are-none](../../../conformance/02-types/list-first-last-and-get-of-nothing-are-none.kav) | basic | positive | is_empty with first and last |
