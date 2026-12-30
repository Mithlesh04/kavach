# std.tensor.concatenate

`tensor.concatenate(parts: [Tensor<T>], axis: Int = 0)`: the parts one after another along the axis. Spec [14.33](../../../../docs/spec/14-standard-library/33-tensor/README.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it is covered in every category, as a stable item is, and its cases are rewritten when it changes ([format.md](../../format.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-two-vectors](basic-two-vectors.kav) | basic | positive | parts one after another |
| [forms.cases.toml](../forms.cases.toml) | forms | positive, 1 row | the row `concatenate-default-axis`: two ways to write it, as each row's name says |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs.cases.toml](../inputs.cases.toml) | inputs | positive, 1 row | the row `concatenate`: a value a function gave, in a variable and an expression |
| [types.cases.toml](../types.cases.toml) | types | positive, 2 rows | the rows `concatenate-bool`, `concatenate-decimal`: on another item type, as each row's name says |
| [types-generic.cases.toml](../types-generic.cases.toml) | types | positive, 1 row | the row `concatenate`: in a generic function, for two item types |
| [nest.cases.toml](../nest.cases.toml) | nest | positive, 1 row | the row `concatenate`: inside another expression |
| [chain.cases.toml](../chain.cases.toml) | chain | positive, 1 row | the row `concatenate`: its result feeds the next call |
| [places-in-a-task.cases.toml](../places-in-a-task.cases.toml) | places | positive, 1 row | the row `concatenate`: in a spawned task, waited for |
| [places-module-constant.cases.toml](../places-module-constant.cases.toml) | places | positive, 1 row | the row `concatenate`: worked out in a module constant |
| [mix-records-in-a-loop.cases.toml](../mix-records-in-a-loop.cases.toml) | mix | positive, 1 row | the row `concatenate`: on a record's field in a `for` loop over a list, shown in a template |
| [mix-union-payload.cases.toml](../mix-union-payload.cases.toml) | mix | positive, 1 row | the row `concatenate`: on a union variant's payload in a `match` arm |
| [edges.cases.toml](../edges.cases.toml) | edges | positive, 2 rows | the rows `concatenate-empty-part`, `concatenate-one-part`: at an edge value, as each row's name says |
| [misuse.cases.toml](../misuse.cases.toml) | misuse | negative, 1 row | the row `concatenate`: refused when compiling, with its fix |
| [fails.cases.toml](../fails.cases.toml) | fails | failure, 1 row | the row `concatenate`: a value worked out while running breaks its contract or a shape rule: a panic |
| [recipes-shuffle-into-batches](../random-from/recipes-shuffle-into-batches.kav) | recipes | positive | shuffle a dataset into batches, with `std.tensor.random_from` |
| n/a | stages | | its `require`s read the tensor itself, which is never a known value (1.8 names literals and constants of them), so they are checked only while running: see the fails row; every stage gives the same result |
