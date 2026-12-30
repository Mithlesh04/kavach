# std.tensor.Tensor.unique

`t.unique()`: every number once, sorted. Spec [14.33](../../../../docs/spec/14-standard-library/33-tensor/README.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it is covered in every category, as a stable item is, and its cases are rewritten when it changes ([format.md](../../format.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-with-repeats](basic-with-repeats.kav) | basic | positive | each number once |
| [basic-floats-sorted](basic-floats-sorted.kav) | basic | positive | floats, each once, sorted |
| n/a | forms | | one way to write it: the call the basic case shows |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs.cases.toml](../inputs.cases.toml) | inputs | positive, 1 row | the row `unique`: a value a function gave, in a variable and an expression |
| [types.cases.toml](../types.cases.toml) | types | positive, 2 rows | the rows `unique-float32`, `unique-int8`: on another item type, as each row's name says |
| [nest.cases.toml](../nest.cases.toml) | nest | positive, 1 row | the row `unique`: inside another expression |
| [chain.cases.toml](../chain.cases.toml) | chain | positive, 1 row | the row `unique`: its result feeds the next call |
| [places-in-a-task.cases.toml](../places-in-a-task.cases.toml) | places | positive, 1 row | the row `unique`: in a spawned task, waited for |
| [places-module-constant.cases.toml](../places-module-constant.cases.toml) | places | positive, 1 row | the row `unique`: worked out in a module constant |
| [mix-records-in-a-loop.cases.toml](../mix-records-in-a-loop.cases.toml) | mix | positive, 1 row | the row `unique`: on a record's field in a `for` loop over a list, shown in a template |
| [mix-union-payload.cases.toml](../mix-union-payload.cases.toml) | mix | positive, 1 row | the row `unique`: on a union variant's payload in a `match` arm |
| [edges.cases.toml](../edges.cases.toml) | edges | positive, 2 rows | the rows `unique-nan-once`, `unique-empty`: at an edge value, as each row's name says |
| [misuse.cases.toml](../misuse.cases.toml) | misuse | negative, 1 row | the row `unique`: refused when compiling, with its fix |
| n/a | fails | | it never fails: any tensor gives its numbers once, sorted |
| [recipes-standardize-features](../std/recipes-standardize-features.kav) | recipes | positive | standardize two features, with `std.tensor.Tensor.std` |
| [recipes-flag-unusual-sales](../mask/recipes-flag-unusual-sales.kav) | recipes | positive | flag unusual sales, with `std.tensor.Tensor.mask` |
| n/a | stages | | it has no `require` that values known while compiling could break (7.7), so every stage gives the same result |
