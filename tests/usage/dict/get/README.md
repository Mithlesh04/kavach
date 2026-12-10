# dict.get

`d.get(key: K) -> V?` gives the value of `key`, or `none` when the dict doesn't hold it ([2.2](../../../../docs/spec/02-types/02-collections.md)). Keys are compared as `==` compares, with 0.0 and -0.0 one key.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-price](basic-price.kav) | basic | positive | a key held and one missing, with `??` |
| n/a | forms | | it has one form: the method call |
| n/a | layout | | made by the tool from the other cases |
| [inputs-variable-key](inputs-variable-key.kav) | inputs | positive | a key worked out while running |
| [inputs-tuple-key](inputs-tuple-key.kav) | inputs | positive | a tuple key |
| [types.matrix.toml](types.matrix.toml) | types | positive, matrix | keys of every built-in value type; empty, one key and two |
| [nest-in-sum](nest-in-sum.kav) | nest | positive | inside a list's `sum` lambda |
| [chain-optional-method](chain-optional-method.kav) | chain | positive | `get(k)?.upper() ?? "-"` |
| n/a | places | | a method call is an expression: nest and recipes show it in lambdas, loops and functions |
| [mix-optional-values-in-a-match.cases.toml](mix-optional-values-in-a-match.cases.toml) | mix | positive, 4 rows | optional values matched in a `for`, with a guard, then printed whole |
| [mix-dicts-in-a-list](mix-dicts-in-a-list.kav) | mix | positive | dicts in a list, read through `?.` and `??` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 8 rows | missing, empty, case, Unicode, -0.0, tuple and list keys |
| [misuse-wrong-key-type](misuse-wrong-key-type.kav) | misuse | negative | a position given as the key |
| n/a | fails | | it never fails while running |
| [recipes-translate-words](recipes-translate-words.kav) | recipes | positive | words translated with a default |
| [recipes-price-an-order](recipes-price-an-order.kav) | recipes | positive | an order priced from a menu |
| [recipes-nested-settings](recipes-nested-settings.kav) | recipes | positive | a setting read from a section, with a default |
| n/a | stages | | the spec checks none of its values while compiling (1.8 covers operators, indexes and `unwrap`, not this method), so values known while compiling and values worked out while running give the same result in every stage |
| [conformance: map-methods-read-keys-and-values](../../../conformance/02-types/map-methods-read-keys-and-values.kav) | basic | positive | get of a key held and one missing |
| [misuse-types.cases.toml](misuse-types.cases.toml) | misuse | negative, 7 rows | a key of the wrong type for seven key types |
