# std.tensor.arange

`tensor.arange<T: Number>(start: T, end: T, step: T = T(1))`: `start + i * step` while below `end`. Spec [14.33](../../../../docs/spec/14-standard-library/33-tensor/README.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it is covered in every category, as a stable item is, and its cases are rewritten when it changes ([format.md](../../format.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-by-four](basic-by-four.kav) | basic | positive | numbers by a step |
| [basic-counting-down](basic-counting-down.kav) | basic | positive | a negative step: from 1.0 down to 0.25 |
| [forms.cases.toml](../forms.cases.toml) | forms | positive, 2 rows | the rows `arange-default-step`, `arange-named`: two ways to write it, as each row's name says |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs.cases.toml](../inputs.cases.toml) | inputs | positive, 1 row | the row `arange`: a value a function gave, in a variable and an expression |
| [types.cases.toml](../types.cases.toml) | types | positive, 3 rows | the rows `arange-float`, `arange-int8`, `arange-float32`: on another item type, as each row's name says |
| [nest.cases.toml](../nest.cases.toml) | nest | positive, 1 row | the row `arange`: inside another expression |
| [chain.cases.toml](../chain.cases.toml) | chain | positive, 1 row | the row `arange`: its result feeds the next call |
| [places-in-a-task.cases.toml](../places-in-a-task.cases.toml) | places | positive, 1 row | the row `arange`: in a spawned task, waited for |
| [places-module-constant.cases.toml](../places-module-constant.cases.toml) | places | positive, 1 row | the row `arange`: worked out in a module constant |
| [mix-records-in-a-loop.cases.toml](../mix-records-in-a-loop.cases.toml) | mix | positive, 1 row | the row `arange`: on a record's field in a `for` loop over a list, shown in a template |
| [mix-union-payload.cases.toml](../mix-union-payload.cases.toml) | mix | positive, 1 row | the row `arange`: on a union variant's payload in a `match` arm |
| [edges.cases.toml](../edges.cases.toml) | edges | positive, 3 rows | the rows `arange-empty`, `arange-counting-down`, `arange-step-past-the-end`: at an edge value, as each row's name says |
| [misuse.cases.toml](../misuse.cases.toml) | misuse | negative, 1 row | the row `arange`: refused when compiling, with its fix |
| [fails.cases.toml](../fails.cases.toml) | fails | failure, 1 row | the row `arange`: a value worked out while running breaks its contract or a shape rule: a panic |
| [recipes-shuffle-into-batches](../random-from/recipes-shuffle-into-batches.kav) | recipes | positive | shuffle a dataset into batches, with `std.tensor.random_from` |
| [recipes-fill-a-heat-map](../zeros/recipes-fill-a-heat-map.kav) | recipes | positive | fill a heat map's grid, with `std.tensor.zeros` |
| [stages-known-values.cases.toml](../stages-known-values.cases.toml) | stages | negative, 1 row | the row `arange`: known values that break its `require` are a compile error; the `fails` row gives them while running: a panic |
