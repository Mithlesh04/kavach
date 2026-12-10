# dict.contains_key

`d.contains_key(key: K) -> Bool` says whether the dict holds `key` ([2.2](../../../../docs/spec/02-types/02-collections.md)). Keys are compared by value, as `==` compares, with 0.0 and -0.0 one key and NaN one key.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-check-before-reading](basic-check-before-reading.kav) | basic | positive | checked in an `if` |
| n/a | forms | | it has one form: the method call |
| n/a | layout | | made by the tool from the other cases |
| [inputs-computed-key](inputs-computed-key.kav) | inputs | positive | a key made by trim and lower |
| [types.matrix.toml](types.matrix.toml) | types | positive, matrix | keys of every built-in value type; empty, one key and two |
| [nest-in-filter](nest-in-filter.kav) | nest | positive | the test of a list's filter |
| n/a | chain | | it gives a `Bool`, which has no methods to chain |
| n/a | places | | a method call is an expression: nest and recipes show it in lambdas, loops and functions |
| [mix-generic-with-a-bound.cases.toml](mix-generic-with-a-bound.cases.toml) | mix | positive, 5 rows | in a generic function with a `Number` bound, keys of several types |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 7 rows | empty, none value, case, -0.0, tuple, dict and Unicode keys |
| [edges-nan-key](edges-nan-key.kav) | edges | positive | a NaN key found again |
| [misuse-contains](misuse-contains.kav) | misuse | negative | `contains` on a dict |
| n/a | fails | | it never fails while running |
| [recipes-register-each-email-once](recipes-register-each-email-once.kav) | recipes | positive | each email registered once |
| [recipes-word-frequency](recipes-word-frequency.kav) | recipes | positive | how often each word appears |
| [recipes-required-form-fields](recipes-required-form-fields.kav) | recipes | positive | the required fields a form leaves out |
| n/a | stages | | the spec checks none of its values while compiling (1.8 covers operators, indexes and `unwrap`, not this method), so values known while compiling and values worked out while running give the same result in every stage |
| [conformance: map-methods-read-keys-and-values](../../../conformance/02-types/map-methods-read-keys-and-values.kav) | basic | positive | a key held, and one in another case |
