# set.all

`s.all(test: fn(T) -> Bool) -> Bool` says whether every value passes `test`, going through the values in insertion order, as for a list ([14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md)). An empty set gives `true`.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-all-paid](basic-all-paid.kav) | basic | positive | a test all pass, and one not |
| n/a | forms | | it has one form: the method call |
| n/a | layout | | made by the tool from the other cases |
| [inputs-field-lambda](inputs-field-lambda.kav) | inputs | positive | `.booked` on a set of records |
| [inputs-named-function](inputs-named-function.kav) | inputs | positive | a named function |
| n/a | types | | the item types it takes are in edges and in the group's shapes matrix |
| [nest-in-if](nest-in-if.kav) | nest | positive | the test of an `if` |
| n/a | chain | | it gives a `Bool`, which has no methods to chain |
| n/a | places | | a method call is an expression: nest and recipes show it in lambdas, loops and functions |
| n/a | mix | | the recipes use it with other features |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | empty, one, Int8 limits, empty text, sets |
| [misuse-test-gives-int](misuse-test-gives-int.kav) | misuse | negative | a test giving a number |
| n/a | fails | | it fails only where its lambda does |
| [recipes-answers-are-options](recipes-answers-are-options.kav) | recipes | positive | every answer is an option |
| n/a | stages | | the spec checks none of its values while compiling (1.8 covers operators, indexes and `unwrap`, not this method), so values known while compiling and values worked out while running give the same result in every stage |
| [conformance: every-on-a-set-names-all](../../../conformance/14-standard-library/every-on-a-set-names-all.kav) | misuse | negative | `every` names `all` |
| [conformance: sets-walk-like-lists](../../../conformance/14-standard-library/sets-walk-like-lists.kav) | basic | positive | all on numbers, text and an empty set |
