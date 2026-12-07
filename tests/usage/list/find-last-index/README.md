# list.find_last_index

`items.find_last_index(test: fn(T) -> Bool) -> Int?` gives the position of the last item `test` is true for, or `none` ([14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-last-match](basic-last-match.kav) | basic | positive | the last 8 |
| n/a | forms | | it has one form: the method call |
| n/a | layout | | made by the tool from the other cases |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 5 rows | tests on a list from a call, no match |
| n/a | types | | the item types it takes are in edges and in the group's shapes matrix |
| [nest-last-error-line](nest-last-error-line.kav) | nest | positive | the position as an index |
| [chain-after-map](chain-after-map.kav) | chain | positive | map, then find_last_index |
| n/a | places | | a method call is an expression: nest and recipes show it in lambdas, loops and functions |
| n/a | mix | | the recipes use it with other features |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 6 rows | empty, one, only the first, all pass, Unicode, lists |
| [misuse-value-not-test](misuse-value-not-test.kav) | misuse | negative | a value instead of a test |
| n/a | fails | | find_last_index fails only where its test does |
| [recipes-resume-after-last-success](recipes-resume-after-last-success.kav) | recipes | positive | resume after the last step that passed |
| n/a | stages | | it has no `require` on a number and never fails itself, so values known while compiling give nothing different from values worked out while running (1.8, 7.7) |
| [conformance: lists-and-sets-walk-with-for-each-and-find-index](../../../conformance/14-standard-library/lists-and-sets-walk-with-for-each-and-find-index.kav) | edges | positive | last match, records and lists |
