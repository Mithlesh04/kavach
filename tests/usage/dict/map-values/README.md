# dict.map_values

`d.map_values(f: fn(V) -> U) -> {K: U}` gives a new dict with the same keys, in their order, each value through `f` ([14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-double](basic-double.kav) | basic | positive | double each price |
| n/a | forms | | it has one form: the method call |
| n/a | layout | | made by the tool from the other cases |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 4 rows | named function, lambdas to numbers, text, tuples |
| [types.matrix.toml](types.matrix.toml) | types | positive, matrix | keys of every built-in value type; empty, one key and two |
| [nest-in-map-values](nest-in-map-values.kav) | nest | positive | map_values inside map_values |
| [chain-to-list](chain-to-list.kav) | chain | positive | map_values, to_list, sort_by |
| n/a | places | | a method call is an expression: nest and recipes show it in lambdas, loops and functions |
| [mix-union-values-and-a-closure.cases.toml](mix-union-values-and-a-closure.cases.toml) | mix | positive, 4 rows | union values, a lambda closing over a local |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 6 rows | empty, one, Unicode, optionals, lists, tuple keys |
| [misuse-wrong-result-type](misuse-wrong-result-type.kav) | misuse | negative | a lambda giving the wrong type |
| n/a | fails | | it fails only where its lambda does |
| [recipes-convert-prices](recipes-convert-prices.kav) | recipes | positive | prices converted, keys kept |
| [recipes-grade-each-student](recipes-grade-each-student.kav) | recipes | positive | marks totalled, then graded |
| [recipes-vote-shares](recipes-vote-shares.kav) | recipes | positive | each option's share of the votes |
| n/a | stages | | the spec checks none of its values while compiling (1.8 covers operators, indexes and `unwrap`, not this method), so values known while compiling and values worked out while running give the same result in every stage |
| [conformance: dict-map-values-keeps-the-keys](../../../conformance/14-standard-library/dict-map-values-keeps-the-keys.kav) | basic | positive | the keys kept in order |
