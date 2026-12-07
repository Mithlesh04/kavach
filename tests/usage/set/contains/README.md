# set.contains

`s.contains(x: T) -> Bool` says whether the set holds `x`, compared as `==` compares, with 0.0 and -0.0 one value and NaN one value ([14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md), [2.2](../../../../docs/spec/02-types/02-collections.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-allowed](basic-allowed.kav) | basic | positive | a name held and one not |
| n/a | forms | | it has one form: the method call |
| n/a | layout | | made by the tool from the other cases |
| [inputs-tuple-value](inputs-tuple-value.kav) | inputs | positive | a tuple worked out while running |
| n/a | types | | the item types it takes are in edges and in the group's shapes matrix |
| [nest-in-filter](nest-in-filter.kav) | nest | positive | the test of a list's filter |
| n/a | chain | | it gives a `Bool`, which has no methods to chain |
| n/a | places | | a method call is an expression: nest and recipes show it in lambdas, loops and functions |
| n/a | mix | | the recipes use it with other features |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 7 rows | empty, -0.0, case, lists, sets, none, Unicode |
| [ops-nan](../ops-nan.kav) | edges | positive | a NaN worked out twice is found |
| [misuse-includes](misuse-includes.kav) | misuse | negative | `includes` names `contains` |
| n/a | fails | | it never fails while running |
| [recipes-drop-stop-words](recipes-drop-stop-words.kav) | recipes | positive | stop words dropped from a query |
| n/a | stages | | the spec checks none of its values while compiling (1.8 covers operators, indexes and `unwrap`, not this method), so values known while compiling and values worked out while running give the same result in every stage |
| [conformance: equality-compares-contents](../../../conformance/01-basics/equality-compares-contents.kav) | edges | positive | a dict found in another order |
