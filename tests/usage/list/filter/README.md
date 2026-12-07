# list.filter

`xs.filter(test: fn(T) -> Bool) -> [T]` gives a new list of the items `test` is true for, in their order. The list itself doesn't change, and the new list has no limit ([2.2](../../../../docs/spec/02-types/02-collections.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-keep-cheap](basic-keep-cheap.kav) | basic | positive | keep prices below 50 |
| n/a | forms | | it has one form: the method call |
| n/a | layout | | made by the tool from the other cases |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 4 rows | named function, lambdas with not and and |
| [inputs-field-lambda](inputs-field-lambda.kav) | inputs | positive | `filter(.paid)` |
| n/a | types | | the item types it takes are in edges and in the group's shapes matrix |
| [nest-in-map](nest-in-map.kav) | nest | positive | filter inside map |
| [chain-then-map](chain-then-map.kav) | chain | positive | filter, then map |
| n/a | places | | a method call is an expression: nest and recipes show it in lambdas, loops and functions |
| n/a | mix | | the recipes use it with other features |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 7 rows | none kept, all kept, one, Unicode, nested, optionals, repeated |
| [misuse-test-not-bool](misuse-test-not-bool.kav) | misuse | negative | a lambda giving a number |
| n/a | fails | | it fails only where its lambda does |
| [recipes-in-stock-products](recipes-in-stock-products.kav) | recipes | positive | the products in stock |
| n/a | stages | | filter calls its lambda while running; the spec gives it no compile-time result |
| [conformance: list-reading-methods-on-empty-and-full-lists](../../../conformance/02-types/list-reading-methods-on-empty-and-full-lists.kav) | edges | positive | filter of an empty list |
