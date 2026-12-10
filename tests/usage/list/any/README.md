# list.any

`xs.any(test: fn(T) -> Bool) -> Bool` is `true` when `test` is true for at least one item; `false` for an empty list ([2.2](../../../../docs/spec/02-types/02-collections.md), [14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-any-late](basic-any-late.kav) | basic | positive | one delay is over 15 |
| n/a | forms | | it has one form: the method call |
| n/a | layout | | made by the tool from the other cases |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 4 rows | named function, lambdas |
| [types.matrix.toml](types.matrix.toml) | types | positive, matrix | every built-in value type but the floats (their `==` warns), empty, one and many items, and none equal |
| [types-float.matrix.toml](types-float.matrix.toml) | types | warning, matrix | `Float` and `Float32`, whose `==` warns (1.8), empty, one and many items, and none equal |
| [nest-in-if](nest-in-if.kav) | nest | positive | any in an if condition |
| [chain-after-map](chain-after-map.kav) | chain | positive | map, then any |
| n/a | places | | a method call is an expression: nest and recipes show it in lambdas, loops and functions |
| [mix-with-features.cases.toml](mix-with-features.cases.toml) | mix | positive, 11 rows | a match guard on an optional, a chain over records, `try` with `continue`, a `Number` bound, a default argument, an `if` expression over a dict, a channel, `require` and examples, `?.` on an optional field, a test block, inside filter |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 6 rows | one item each way, last passes, Unicode, nested, optionals |
| [misuse-some](misuse-some.kav) | misuse | negative | `some` names any |
| n/a | fails | | it fails only where its lambda does |
| [recipes-flag-late-deliveries](recipes-flag-late-deliveries.kav) | recipes | positive | one late delivery is enough |
| [recipes-flag-allergens-on-a-menu](recipes-flag-allergens-on-a-menu.kav) | recipes | positive | dishes with any allergen in them |
| [recipes-alert-on-high-cpu](recipes-alert-on-high-cpu.kav) | recipes | positive | servers with any reading over 90 |
| n/a | stages | | any calls its lambda while running; the spec gives it no compile-time result |
| [conformance: list-reading-methods-on-empty-and-full-lists](../../../conformance/02-types/list-reading-methods-on-empty-and-full-lists.kav) | edges | positive | any of an empty list is false |
