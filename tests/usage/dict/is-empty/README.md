# dict.is_empty

`d.is_empty() -> Bool` says whether the dict holds no keys ([2.2](../../../../docs/spec/02-types/02-collections.md)). A key whose value is `none` is still a key.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-empty-cart](basic-empty-cart.kav) | basic | positive | an empty cart |
| n/a | forms | | it has one form: the method call |
| n/a | layout | | made by the tool from the other cases |
| [inputs-parameter](inputs-parameter.kav) | inputs | positive | a parameter, empty and not |
| [types.matrix.toml](types.matrix.toml) | types | positive, matrix | keys of every built-in value type; empty, one key and two |
| [nest-in-condition](nest-in-condition.kav) | nest | positive | inside `not … and …` |
| [chain-after-to-list](chain-after-to-list.kav) | chain | positive | to_list, filter, is_empty |
| n/a | places | | a method call is an expression: nest and recipes show it in lambdas, loops and functions |
| [mix-fail-match-and-catch.cases.toml](mix-fail-match-and-catch.cases.toml) | mix | positive, 4 rows | in a function that can fail, matched and caught |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | empty, one, none value, empty list value, max 0 |
| [edges-after-removing-all](edges-after-removing-all.kav) | edges | positive | empty again after remove |
| [misuse-bang](misuse-bang.kav) | misuse | negative | `!` instead of `not` |
| n/a | fails | | it never fails while running |
| [recipes-show-a-cart](recipes-show-a-cart.kav) | recipes | positive | a cart, or a message when empty |
| [recipes-form-errors](recipes-form-errors.kav) | recipes | positive | a form saved when it has no errors |
| [recipes-drain-a-job-queue](recipes-drain-a-job-queue.kav) | recipes | positive | jobs run by priority until none are left |
| n/a | stages | | the spec checks none of its values while compiling (1.8 covers operators, indexes and `unwrap`, not this method), so values known while compiling and values worked out while running give the same result in every stage |
| [conformance: map-methods-read-keys-and-values](../../../conformance/02-types/map-methods-read-keys-and-values.kav) | basic | positive | is_empty of a dict and an empty one |
