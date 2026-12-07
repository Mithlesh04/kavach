# list.find_index

`items.find_index(test: fn(T) -> Bool) -> Int?` gives the position of the first item `test` is true for, or `none` ([14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-position-of-word](basic-position-of-word.kav) | basic | positive | the first four-letter word |
| n/a | forms | | it has one form: the method call |
| n/a | layout | | made by the tool from the other cases |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 5 rows | tests on a list from a call, no match |
| n/a | types | | the item types it takes are in edges and in the group's shapes matrix |
| [nest-index-into-prices](nest-index-into-prices.kav) | nest | positive | the position as an index |
| [chain-after-slice](chain-after-slice.kav) | chain | positive | find_index on a slice |
| n/a | places | | a method call is an expression: nest and recipes show it in lambdas, loops and functions |
| n/a | mix | | the recipes use it with other features |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 6 rows | empty, one, last, Chars, tuples, optionals |
| [misuse-find-first-index](misuse-find-first-index.kav) | misuse | negative | `find_first_index` |
| n/a | fails | | find_index fails only where its test does |
| [recipes-first-day-over-budget](recipes-first-day-over-budget.kav) | recipes | positive | the first day over budget |
| n/a | stages | | it has no `require` on a number and never fails itself, so values known while compiling give nothing different from values worked out while running (1.8, 7.7) |
| [conformance: lists-and-sets-walk-with-for-each-and-find-index](../../../conformance/14-standard-library/lists-and-sets-walk-with-for-each-and-find-index.kav) | edges | positive | first match, no match, empty list, records and lists |
| [conformance: camel-case-method-names-name-snake-case](../../../conformance/14-standard-library/camel-case-method-names-name-snake-case.kav) | misuse | negative | `findIndex` |
