# set.all

`s.all(test: fn(T) -> Bool) -> Bool` says whether every value passes `test`, going through the values in insertion order, as for a list ([14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md)). An empty set gives `true`.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-all-paid](basic-all-paid.kav) | basic | positive | a test all pass, and one not |
| n/a | forms | | it has one form: the method call |
| n/a | layout | | made by the tool from the other cases |
| [inputs-field-lambda](inputs-field-lambda.kav) | inputs | positive | `.booked` on a set of records |
| [inputs-named-function](inputs-named-function.kav) | inputs | positive | a named function |
| [types.matrix.toml](types.matrix.toml) | types | positive, matrix | every built-in value type but the floats, whose `==` with 2.5 warns (1.8); the sample alone, with another, and missing |
| [types-float.matrix.toml](types-float.matrix.toml) | types | warning, matrix | `Float` and `Float32`, whose `==` with 2.5 warns (1.8); the sample alone, with another, and missing |
| [nest-in-if](nest-in-if.kav) | nest | positive | the test of an `if` |
| n/a | chain | | it gives a `Bool`, which has no methods to chain |
| n/a | places | | a method call is an expression: nest and recipes show it in lambdas, loops and functions |
| [mix-generic-bound-in-a-match-guard.cases.toml](mix-generic-bound-in-a-match-guard.cases.toml) | mix | positive, 6 rows | in a generic function with a `Number` bound, as a `match` guard |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | empty, one, Int8 limits, empty text, sets |
| [misuse-test-gives-int](misuse-test-gives-int.kav) | misuse | negative | a test giving a number |
| n/a | fails | | it fails only where its lambda does |
| [recipes-answers-are-options](recipes-answers-are-options.kav) | recipes | positive | every answer is an option |
| [recipes-order-ready-to-ship](recipes-order-ready-to-ship.kav) | recipes | positive | an order ships when every item is packed |
| [recipes-who-may-publish](recipes-who-may-publish.kav) | recipes | positive | users who hold every permission needed |
| n/a | stages | | the spec checks none of its values while compiling (1.8 covers operators, indexes and `unwrap`, not this method), so values known while compiling and values worked out while running give the same result in every stage |
| [conformance: every-on-a-set-names-all](../../../conformance/14-standard-library/every-on-a-set-names-all.kav) | misuse | negative | `every` names `all` |
| [conformance: sets-walk-like-lists](../../../conformance/14-standard-library/sets-walk-like-lists.kav) | basic | positive | all on numbers, text and an empty set |
