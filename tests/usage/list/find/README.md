# list.find

`items.find(test: fn(T) -> Bool) -> T?` gives the first item `test` is true for, or `none` when there is none ([14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-first-over](basic-first-over.kav) | basic | positive | the first price over 100 |
| n/a | forms | | it has one form: the method call |
| n/a | layout | | made by the tool from the other cases |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 4 rows | tests on numbers, text, two tests, no match |
| [inputs-named-function](inputs-named-function.kav) | inputs | positive | a named function in the test, a list from a call |
| n/a | types | | the item types it takes are in edges and in the group's shapes matrix |
| [nest-look-up-names](nest-look-up-names.kav) | nest | positive | find inside map |
| [chain-after-filter](chain-after-filter.kav) | chain | positive | filter, then find |
| n/a | places | | a method call is an expression: nest and recipes show it in lambdas, loops and functions |
| n/a | mix | | the recipes use it with other features |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 7 rows | empty, last, first, Bools, lists, largest Int, Unicode |
| [misuse-value-not-test](misuse-value-not-test.kav) | misuse | negative | a value instead of a test |
| n/a | fails | | find fails only where its test does |
| [recipes-look-up-a-user-by-email](recipes-look-up-a-user-by-email.kav) | recipes | positive | a user found by a typed email |
| n/a | stages | | it has no `require` on a number and never fails itself, so values known while compiling give nothing different from values worked out while running (1.8, 7.7) |
| [conformance: find-and-index-of-give-none-when-missing](../../../conformance/14-standard-library/find-and-index-of-give-none-when-missing.kav) | edges | positive | no match, several matches, empty list |
| [conformance: list-methods](../../../conformance/14-standard-library/list-methods.kav) | basic | positive | find with `??` |
