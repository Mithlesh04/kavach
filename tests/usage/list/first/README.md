# list.first

`xs.first() -> T?` gives the first item, or `none` for an empty list ([2.2](../../../../docs/spec/02-types/02-collections.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-earliest](basic-earliest.kav) | basic | positive | the first alarm |
| n/a | forms | | it has one form: the method call |
| n/a | layout | | made by the tool from the other cases |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 6 rows | literal, variable, sort, slice, empty filter, range |
| [types.matrix.toml](types.matrix.toml) | types | positive, matrix | every built-in value type, empty, one and many items |
| [nest-in-template](nest-in-template.kav) | nest | positive | inside a template string |
| [chain-optional-method](chain-optional-method.kav) | chain | positive | `sort_by(…).first()?.hours` |
| n/a | places | | a method call is an expression: nest and recipes show it in lambdas, loops and functions |
| [mix-with-features.cases.toml](mix-with-features.cases.toml) | mix | positive, 10 rows | `match` with `none`, a generic bound after `sort`, `if let` in `while`, an error function with `try`, a dict of lists with `??`, tasks, tuples taken apart, `?.` in a method, examples, a frozen list |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | empty, one, Unicode, empty inner list, largest Int |
| [misuse-optional-arithmetic](misuse-optional-arithmetic.kav) | misuse | negative | `first() * 2` is refused |
| n/a | fails | | it never fails while running |
| [recipes-next-free-slot](recipes-next-free-slot.kav) | recipes | positive | the earliest free slot |
| [recipes-earliest-open-task](recipes-earliest-open-task.kav) | recipes | positive | the open task due first |
| [recipes-default-shipping-address](recipes-default-shipping-address.kav) | recipes | positive | the first saved address, or ask at checkout |
| n/a | stages | | first never fails: an empty list gives none, known or not |
| [conformance: list-first-last-and-get-of-nothing-are-none](../../../conformance/02-types/list-first-last-and-get-of-nothing-are-none.kav) | edges | positive | first of an empty list |
