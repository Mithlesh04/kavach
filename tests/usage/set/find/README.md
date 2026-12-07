# set.find

`s.find(test: fn(T) -> Bool) -> T?` gives the first value, in insertion order, that passes `test`, or `none` ([14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-first-match](basic-first-match.kav) | basic | positive | the first amount over 100 |
| n/a | forms | | it has one form: the method call |
| n/a | layout | | made by the tool from the other cases |
| [inputs-named-function](inputs-named-function.kav) | inputs | positive | a named function |
| n/a | types | | the item types it takes are in edges and in the group's shapes matrix |
| [nest-in-map](nest-in-map.kav) | nest | positive | inside a list's map |
| [chain-optional-method](chain-optional-method.kav) | chain | positive | `find(…)?.upper() ?? "-"` |
| n/a | places | | a method call is an expression: nest and recipes show it in lambdas, loops and functions |
| n/a | mix | | the recipes use it with other features |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 6 rows | empty, none passes, first of many, a repeat, Unicode, lists |
| [misuse-value-not-test](misuse-value-not-test.kav) | misuse | negative | a value given instead of a test |
| n/a | fails | | it fails only where its lambda does |
| [recipes-first-free-username](recipes-first-free-username.kav) | recipes | positive | the first free username |
| n/a | stages | | the spec checks none of its values while compiling (1.8 covers operators, indexes and `unwrap`, not this method), so values known while compiling and values worked out while running give the same result in every stage |
| [conformance: sets-walk-like-lists](../../../conformance/14-standard-library/sets-walk-like-lists.kav) | basic | positive | find on numbers and an empty set |
