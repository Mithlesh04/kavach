# std.tensor.Tensor.percentile

`t.percentile(q: Float)`: the `q`th percentile, by linear interpolation, as NumPy's default. Spec [14.33](../../../../docs/spec/14-standard-library/33-tensor/README.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it is covered in every category, as a stable item is, and its cases are rewritten when it changes ([format.md](../../format.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-the-first-quartile](basic-the-first-quartile.kav) | basic | positive | a percentile |
| [basic-the-median-between-two](basic-the-median-between-two.kav) | basic | positive | the 50th, between the two middle numbers |
| [forms.cases.toml](../forms.cases.toml) | forms | positive, 1 row | the row `percentile`: two ways to write it, as each row's name says |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs.cases.toml](../inputs.cases.toml) | inputs | positive, 1 row | the row `percentile`: a value a function gave, in a variable and an expression |
| [types.cases.toml](../types.cases.toml) | types | positive, 1 row | the row `percentile-float32`: on another item type, as each row's name says |
| [nest.cases.toml](../nest.cases.toml) | nest | positive, 1 row | the row `percentile`: inside another expression |
| [chain.cases.toml](../chain.cases.toml) | chain | positive, 1 row | the row `percentile`: its result feeds the next call |
| [places-in-a-task.cases.toml](../places-in-a-task.cases.toml) | places | positive, 1 row | the row `percentile`: in a spawned task, waited for |
| [places-module-constant.cases.toml](../places-module-constant.cases.toml) | places | positive, 1 row | the row `percentile`: worked out in a module constant |
| [mix-records-in-a-loop.cases.toml](../mix-records-in-a-loop.cases.toml) | mix | positive, 1 row | the row `percentile`: on a record's field in a `for` loop over a list, shown in a template |
| [mix-union-payload.cases.toml](../mix-union-payload.cases.toml) | mix | positive, 1 row | the row `percentile`: on a union variant's payload in a `match` arm |
| [edges.cases.toml](../edges.cases.toml) | edges | positive, 3 rows | the rows `percentile-zero`, `percentile-one-number`, `percentile-empty`: at an edge value, as each row's name says |
| [misuse.cases.toml](../misuse.cases.toml) | misuse | negative, 1 row | the row `percentile`: refused when compiling, with its fix |
| [fails.cases.toml](../fails.cases.toml) | fails | failure, 1 row | the row `percentile`: a value worked out while running breaks its contract or a shape rule: a panic |
| [recipes-grades-per-student](../of-rows/recipes-grades-per-student.kav) | recipes | positive | grades per student: averages, best, top scores, passes, median, with `std.tensor.of_rows` |
| [stages-known-values.cases.toml](../stages-known-values.cases.toml) | stages | negative, 1 row | the row `percentile`: known values that break its `require` are a compile error; the `fails` row gives them while running: a panic |
