# std.tensor.Tensor.sample

`t.sample(key, temperature: Float = 1.0, top_k: Int? = none, top_p: Float = 1.0) -> Int`: an index drawn from logits by a key. Spec [14.33](../../../../docs/spec/14-standard-library/33-tensor/README.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it is covered in every category, as a stable item is, and its cases are rewritten when it changes ([format.md](../../format.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-greedy](basic-greedy.kav) | basic | positive | drawing an index from logits |
| [forms-keyed.cases.toml](../forms-keyed.cases.toml) | forms | positive, 1 row | the row `sample-greedy`: two ways to write it, with a key |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs-keyed.cases.toml](../inputs-keyed.cases.toml) | inputs | positive, 1 row | the row `sample`: a key or a number a function gave, in a variable |
| [types-keyed.cases.toml](../types-keyed.cases.toml) | types | positive, 1 row | the row `sample-float32`: on `Float32`, with a key |
| [nest-keyed.cases.toml](../nest-keyed.cases.toml) | nest | positive, 1 row | the row `sample`: inside another expression, with a key |
| [chain-keyed.cases.toml](../chain-keyed.cases.toml) | chain | positive, 1 row | the row `sample`: its result feeds the next call, with a key |
| [places-in-a-task-keyed.cases.toml](../places-in-a-task-keyed.cases.toml) | places | positive, 1 row | the row `sample`: in a spawned task, with a key, waited for |
| [places-module-constant-keyed.cases.toml](../places-module-constant-keyed.cases.toml) | places | positive, 1 row | the row `sample`: worked out in a module constant, from a key: no capability |
| [mix-records-in-a-loop-keyed.cases.toml](../mix-records-in-a-loop-keyed.cases.toml) | mix | positive, 1 row | the row `sample`: on a record's field in a `for` loop over a list, with a key |
| [mix-union-payload-keyed.cases.toml](../mix-union-payload-keyed.cases.toml) | mix | positive, 1 row | the row `sample`: on a union variant's payload in a `match` arm, with a key |
| [edges-keyed.cases.toml](../edges-keyed.cases.toml) | edges | positive, 3 rows | the rows `sample-masked-by-minus-inf`, `sample-top-k-past-the-length`, `sample-smallest-top-p`: at an edge value, with a key |
| [misuse-keyed.cases.toml](../misuse-keyed.cases.toml) | misuse | negative, 1 row | the row `sample`: refused when compiling, with its fix |
| [fails-keyed.cases.toml](../fails-keyed.cases.toml) | fails | failure, 1 row | the row `sample`: a value worked out while running breaks its contract or a shape rule: a panic |
| [recipes-pick-the-next-word](recipes-pick-the-next-word.kav) | recipes | positive | pick the next word from logits |
| [stages-known-values-keyed.cases.toml](../stages-known-values-keyed.cases.toml) | stages | negative, 3 rows | the rows `sample-temperature`, `sample-top-k`, `sample-top-p`: known values that break its `require` are a compile error; the `fails` row gives them while running: a panic |
