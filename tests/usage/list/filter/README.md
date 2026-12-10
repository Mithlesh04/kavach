# list.filter

`xs.filter(test: fn(T) -> Bool) -> [T]` gives a new list of the items `test` is true for, in their order. The list itself doesn't change, and the new list has no limit ([2.2](../../../../docs/spec/02-types/02-collections.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-keep-cheap](basic-keep-cheap.kav) | basic | positive | keep prices below 50 |
| n/a | forms | | it has one form: the method call |
| n/a | layout | | made by the tool from the other cases |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 4 rows | named function, lambdas with not and and |
| [inputs-field-lambda](inputs-field-lambda.kav) | inputs | positive | `filter(.paid)` |
| [types.matrix.toml](types.matrix.toml) | types | positive, matrix | every built-in value type but the floats (their `==` warns), empty, one and many items, and twice |
| [types-float.matrix.toml](types-float.matrix.toml) | types | warning, matrix | `Float` and `Float32`, whose `==` warns (1.8), empty, one and many items, and twice |
| [nest-in-map](nest-in-map.kav) | nest | positive | filter inside map |
| [chain-then-map](chain-then-map.kav) | chain | positive | filter, then map |
| n/a | places | | a method call is an expression: nest and recipes show it in lambdas, loops and functions |
| [mix-with-features.cases.toml](mix-with-features.cases.toml) | mix | positive, 13 rows | in a match arm with a guard, a chain over records, optional fields with `if let`, tuples in `for`, an error function with `try`, a generic bound, a closure in `while`, tasks, a default argument, a method, an example, a test block, a frozen list |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 7 rows | none kept, all kept, one, Unicode, nested, optionals, repeated |
| [misuse-test-not-bool](misuse-test-not-bool.kav) | misuse | negative | a lambda giving a number |
| n/a | fails | | it fails only where its lambda does |
| [recipes-in-stock-products](recipes-in-stock-products.kav) | recipes | positive | the products in stock |
| [recipes-overdue-library-books](recipes-overdue-library-books.kav) | recipes | positive | loans past 14 days, with their fines |
| [recipes-drop-bad-sensor-readings](recipes-drop-bad-sensor-readings.kav) | recipes | positive | readings outside a sane range dropped before the average |
| n/a | stages | | filter calls its lambda while running; the spec gives it no compile-time result |
| [conformance: list-reading-methods-on-empty-and-full-lists](../../../conformance/02-types/list-reading-methods-on-empty-and-full-lists.kav) | edges | positive | filter of an empty list |
