# list.is_empty

`xs.is_empty() -> Bool` is `true` when the list has no items ([2.2](../../../../docs/spec/02-types/02-collections.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-no-orders](basic-no-orders.kav) | basic | positive | an empty and a full list |
| n/a | forms | | it has one form: the method call |
| n/a | layout | | made by the tool from the other cases |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 6 rows | literal, variable, joined lists, filter result, slice, range |
| n/a | types | | the item types it takes are in edges and in the group's shapes matrix |
| [nest-in-condition](nest-in-condition.kav) | nest | positive | inside `not` in an `if` |
| [chain-after-pop](chain-after-pop.kav) | chain | positive | after filter and map, and after pop |
| n/a | places | | a method call is an expression: nest and recipes show it in lambdas, loops and functions |
| n/a | mix | | the recipes use it with other features |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 6 rows | items that look empty are still items |
| [misuse-not-on-a-list](misuse-not-on-a-list.kav) | misuse | negative | `not queue` on a list is refused |
| n/a | fails | | it never fails while running |
| [recipes-show-the-next-task](recipes-show-the-next-task.kav) | recipes | positive | the next task, or nothing left |
| n/a | stages | | is_empty never fails, and gives the same answer at every stage |
| [conformance: list-first-last-and-get-of-nothing-are-none](../../../conformance/02-types/list-first-last-and-get-of-nothing-are-none.kav) | basic | positive | is_empty with first and last |
