# list.map

`xs.map(f: fn(T) -> U) -> [U]` gives a new list with `f` of each item, in order. The list itself doesn't change, and the new list has no limit ([2.2](../../../../docs/spec/02-types/02-collections.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-double](basic-double.kav) | basic | positive | double each portion |
| n/a | forms | | it has one form: the method call |
| n/a | layout | | made by the tool from the other cases |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 4 rows | named function, lambdas to numbers, text, tuples |
| [inputs-field-lambda](inputs-field-lambda.kav) | inputs | positive | `map(.name)` |
| [inputs-block-lambda](inputs-block-lambda.kav) | inputs | positive | a lambda with a block body |
| [types.matrix.toml](types.matrix.toml) | types | positive, matrix | every built-in value type but the floats (their `==` warns), empty, one and many items |
| [types-float.matrix.toml](types-float.matrix.toml) | types | warning, matrix | `Float` and `Float32`, whose `==` warns (1.8), empty, one and many items |
| [nest-map-in-map](nest-map-in-map.kav) | nest | positive | map inside map |
| [chain-then-filter](chain-then-filter.kav) | chain | positive | map, filter, len |
| n/a | places | | a method call is an expression: nest and recipes show it in lambdas, loops and functions |
| [mix-with-features.cases.toml](mix-with-features.cases.toml) | mix | positive, 11 rows | a match in the lambda, optionals with `??`, tuples in `for`, a chain over nested lists, `try` in the lambda, a Number bound, a method's closure, a range in a task, dict reads, an example, records printed |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 7 rows | empty, one, Unicode, nested, optionals, Int8 widened, Bools |
| [misuse-gives-nothing](misuse-gives-nothing.kav) | misuse | negative | a lambda that only prints |
| [fails-index-in-lambda](fails-index-in-lambda.kav) | fails | failure | an index out of range inside the lambda |
| [recipes-prices-with-tax](recipes-prices-with-tax.kav) | recipes | positive | each price with tax |
| [recipes-blog-post-links](recipes-blog-post-links.kav) | recipes | positive | links for the published posts |
| [recipes-weather-in-fahrenheit](recipes-weather-in-fahrenheit.kav) | recipes | positive | each day's city temperatures turned into Fahrenheit |
| n/a | stages | | map calls its lambda while running; the spec gives it no compile-time result |
| [conformance: list-reading-methods-on-empty-and-full-lists](../../../conformance/02-types/list-reading-methods-on-empty-and-full-lists.kav) | edges | positive | map of an empty list |
