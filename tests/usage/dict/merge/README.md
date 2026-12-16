# dict.merge

`a.merge(b) -> {K: V}` gives a new dict with the keys of both, and `b`'s value where both have one: `a`'s keys in their order, then those only `b` has, in `b`'s. Neither dict changes, and the new one has no limit ([14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-settings-over-defaults](basic-settings-over-defaults.kav) | basic | positive | merge gives the defaults with the settings a user gave in their place. |
| [forms-kept-in-the-same-variable](forms-kept-in-the-same-variable.kav) | forms | positive | merge changes neither dict: `a = a.merge(b)` keeps the result in the same variable. |
| n/a | layout | | made by the tool from the other cases |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 5 rows | a dict written in the call, a key in brackets, a call, itself, a missing dict with `??` |
| [types-values.cases.toml](types-values.cases.toml) | types | positive, rows from values | values of every type of values.toml |
| [types.matrix.toml](types.matrix.toml) | types | positive, matrix | keys of every type of values.toml: the same key, one of its own, both shared |
| [nest.cases.toml](nest.cases.toml) | nest | positive, 3 rows | in its own argument, a loop's header, another dict |
| [chain.cases.toml](chain.cases.toml) | chain | positive, 5 rows | merged again, `keys`, `values`, `map_values`, read by a key |
| [places.cases.toml](places.cases.toml) | places | positive, 4 rows | a module constant, a fold's function, a method, a task |
| [mix.cases.toml](mix.cases.toml) | mix | positive, 5 rows | a generic function, a frozen dict, a dict pattern, records as values, a `match` |
| [edges-keys-that-are-one-key](edges-keys-that-are-one-key.kav) | edges | positive | 0.0 and -0.0 are one key and NaN is one key, so merge takes the second dict's values for them. |
| [edges-no-limit-on-the-result](edges-no-limit-on-the-result.kav) | edges | positive | The merged dict has no limit, though both dicts it is made from are full. |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 10 rows | empty sides, the order of the result, `none` as a value, inner dicts replaced whole, tuple and Unicode keys |
| [misuse-update](misuse-update.kav) | misuse | negative | update is another language's way to change a dict in place: the error names `a = a.merge(b)`. |
| [misuse.cases.toml](misuse.cases.toml) | misuse | negative, 6 rows | values and keys of another type, a list of pairs, `|`, `+`, two dicts at once |
| n/a | fails | | it has nothing that can fail |
| [recipes-new-prices-for-some-drinks](recipes-new-prices-for-some-drinks.kav) | recipes | positive | A price list is updated with the few prices that changed, and the menu keeps its order. |
| [recipes-settings-in-layers](recipes-settings-in-layers.kav) | recipes | positive | A program's settings come from its defaults, then the settings file, then the command line: the last one that names a setting wins. |
| n/a | stages | | the spec checks none of its values while compiling (1.8 covers operators, indexes and `unwrap`, not this method), so known values and values worked out while running give the same result in every stage |
| [conformance: dict-merge-keeps-the-others-values](../../../conformance/14-standard-library/dict-merge-keeps-the-others-values.kav) | basic | conformance | `b`'s value wins, `a` and `b` stay; linked, not copied |
