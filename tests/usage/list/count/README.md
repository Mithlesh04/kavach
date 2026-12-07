# list.count

`items.count(test: fn(T) -> Bool) -> Int` gives how many items `test` is true for ([14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md)). Text has its own `count(part)`, a different item.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-passing-scores](basic-passing-scores.kav) | basic | positive | scores of 40 or more |
| n/a | forms | | it has one form: the method call |
| n/a | layout | | made by the tool from the other cases |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 5 rows | tests on a list from a call, all and none |
| n/a | types | | the item types it takes are in edges and in the group's shapes matrix |
| [nest-per-row](nest-per-row.kav) | nest | positive | count inside map |
| [chain-after-split](chain-after-split.kav) | chain | positive | split, then count |
| n/a | places | | a method call is an expression: nest and recipes show it in lambdas, loops and functions |
| n/a | mix | | the recipes use it with other features |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 6 rows | empty, one, Bools, Unicode, a thousand items, lists |
| [misuse-value-not-test](misuse-value-not-test.kav) | misuse | negative | a value instead of a test |
| n/a | fails | | count fails only where its test does |
| [recipes-count-server-errors](recipes-count-server-errors.kav) | recipes | positive | server errors among requests |
| n/a | stages | | it has no `require` on a number and never fails itself, so values known while compiling give nothing different from values worked out while running (1.8, 7.7) |
| [conformance: list-count-needs-a-bool-test](../../../conformance/14-standard-library/list-count-needs-a-bool-test.kav) | misuse | negative | a test that gives a number |
| [conformance: find-and-index-of-give-none-when-missing](../../../conformance/14-standard-library/find-and-index-of-give-none-when-missing.kav) | edges | positive | 0 when nothing passes |
