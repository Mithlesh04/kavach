# list.any

`xs.any(test: fn(T) -> Bool) -> Bool` is `true` when `test` is true for at least one item; `false` for an empty list ([2.2](../../../../docs/spec/02-types/02-collections.md), [14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-any-late](basic-any-late.kav) | basic | positive | one delay is over 15 |
| n/a | forms | | it has one form: the method call |
| n/a | layout | | made by the tool from the other cases |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 4 rows | named function, lambdas |
| n/a | types | | the item types it takes are in edges and in the group's shapes matrix |
| [nest-in-if](nest-in-if.kav) | nest | positive | any in an if condition |
| [chain-after-map](chain-after-map.kav) | chain | positive | map, then any |
| n/a | places | | a method call is an expression: nest and recipes show it in lambdas, loops and functions |
| n/a | mix | | the recipes use it with other features |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 6 rows | one item each way, last passes, Unicode, nested, optionals |
| [misuse-some](misuse-some.kav) | misuse | negative | `some` names any |
| n/a | fails | | it fails only where its lambda does |
| [recipes-flag-late-deliveries](recipes-flag-late-deliveries.kav) | recipes | positive | one late delivery is enough |
| n/a | stages | | any calls its lambda while running; the spec gives it no compile-time result |
| [conformance: list-reading-methods-on-empty-and-full-lists](../../../conformance/02-types/list-reading-methods-on-empty-and-full-lists.kav) | edges | positive | any of an empty list is false |
