# std.tensor.normal_from

`tensor.normal_from<T: Floating>(key: random.Key, shape: [Int], mean: T = 0.0, std: T = 1.0) -> Tensor<T> ! MemoryError`: each number `mean + std * z`, `z` as `key.normal<T>()` gives it, with no `uses Random`. Spec [14.33](../../../../docs/spec/14-standard-library/33-tensor/README.md), keys in [14.15](../../../../docs/spec/14-standard-library/15-random.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it is covered in every category, as a stable item is, and its cases are rewritten when it changes ([format.md](../../format.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-layer-weights](basic-layer-weights.kav) | basic | positive | the spec's layer of weights: a key folded, `std: 0.02`, shape [256, 256] |
| [basic-no-spread-gives-the-mean](basic-no-spread-gives-the-mean.kav) | basic | positive | `std: 0.0`: every number is the mean |
| [forms-keyed.cases.toml](../forms-keyed.cases.toml) | forms | positive, 1 row | the row `normal-from`: two ways to write it, with a key |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs-keyed.cases.toml](../inputs-keyed.cases.toml) | inputs | positive, 1 row | the row `normal-from`: a key or a number a function gave, in a variable |
| [types-keyed.cases.toml](../types-keyed.cases.toml) | types | positive, 1 row | the row `normal-from-float32`: on `Float32`, with a key |
| [nest-keyed.cases.toml](../nest-keyed.cases.toml) | nest | positive, 1 row | the row `normal-from`: inside another expression, with a key |
| [chain-keyed.cases.toml](../chain-keyed.cases.toml) | chain | positive, 1 row | the row `normal-from`: its result feeds the next call, with a key |
| [places-in-a-task-keyed.cases.toml](../places-in-a-task-keyed.cases.toml) | places | positive, 1 row | the row `normal-from`: in a spawned task, with a key, waited for |
| [places-module-constant-keyed.cases.toml](../places-module-constant-keyed.cases.toml) | places | positive, 1 row | the row `normal-from`: worked out in a module constant, from a key: no capability |
| [mix-records-in-a-loop-keyed.cases.toml](../mix-records-in-a-loop-keyed.cases.toml) | mix | positive, 1 row | the row `normal-from`: on a record's field in a `for` loop over a list, with a key |
| [mix-union-payload-keyed.cases.toml](../mix-union-payload-keyed.cases.toml) | mix | positive, 1 row | the row `normal-from`: on a union variant's payload in a `match` arm, with a key |
| [edges-keyed.cases.toml](../edges-keyed.cases.toml) | edges | positive, 1 row | the row `normal-from-empty`: at an edge value, with a key |
| [misuse-keyed.cases.toml](../misuse-keyed.cases.toml) | misuse | negative, 1 row | the row `normal-from`: refused when compiling, with its fix |
| [fails-keyed.cases.toml](../fails-keyed.cases.toml) | fails | failure, 1 row | the row `normal-from`: a value worked out while running breaks its contract or a shape rule: a panic |
| [recipes-shuffle-into-batches](../random-from/recipes-shuffle-into-batches.kav) | recipes | positive | shuffle a dataset into batches, with `std.tensor.random_from` |
| [stages-known-values-keyed.cases.toml](../stages-known-values-keyed.cases.toml) | stages | negative, 1 row | the row `normal-from`: known values that break its `require` are a compile error; the `fails` row gives them while running: a panic |
