# std.tensor.of_rows

`tensor.of_rows(rows: [[T]]) -> Tensor<T>`: a matrix from its rows, all of one length. Spec [14.33](../../../../docs/spec/14-standard-library/33-tensor/README.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it is covered in every category, as a stable item is, and its cases are rewritten when it changes ([format.md](../../format.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-two-rows](basic-two-rows.kav) | basic | positive | a matrix from its rows |
| [forms.cases.toml](../forms.cases.toml) | forms | positive, 1 row | the row `of-rows`: two ways to write it, as each row's name says |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs.cases.toml](../inputs.cases.toml) | inputs | positive, 1 row | the row `of-rows`: a value a function gave, in a variable and an expression |
| [types.cases.toml](../types.cases.toml) | types | positive, 2 rows | the rows `of-rows-int16`, `of-rows-bool`: on another item type, as each row's name says |
| [nest.cases.toml](../nest.cases.toml) | nest | positive, 1 row | the row `of-rows`: inside another expression |
| [chain.cases.toml](../chain.cases.toml) | chain | positive, 1 row | the row `of-rows`: its result feeds the next call |
| [places-in-a-task.cases.toml](../places-in-a-task.cases.toml) | places | positive, 1 row | the row `of-rows`: in a spawned task, waited for |
| [places-module-constant.cases.toml](../places-module-constant.cases.toml) | places | positive, 1 row | the row `of-rows`: worked out in a module constant |
| [mix-records-in-a-loop.cases.toml](../mix-records-in-a-loop.cases.toml) | mix | positive, 1 row | the row `of-rows`: on a record's field in a `for` loop over a list, shown in a template |
| [mix-union-payload.cases.toml](../mix-union-payload.cases.toml) | mix | positive, 1 row | the row `of-rows`: on a union variant's payload in a `match` arm |
| [edges.cases.toml](../edges.cases.toml) | edges | positive, 2 rows | the rows `of-rows-one-row`, `of-rows-empty-rows`: at an edge value, as each row's name says |
| [misuse.cases.toml](../misuse.cases.toml) | misuse | negative, 1 row | the row `of-rows`: refused when compiling, with its fix |
| [fails.cases.toml](../fails.cases.toml) | fails | failure, 1 row | the row `of-rows`: a value worked out while running breaks its contract or a shape rule: a panic |
| [recipes-grades-per-student](recipes-grades-per-student.kav) | recipes | positive | grades per student: averages, best, top scores, passes, median |
| [recipes-standardize-features](../std/recipes-standardize-features.kav) | recipes | positive | standardize two features, with `std.tensor.Tensor.std` |
| [recipes-main-direction-of-points](../eig/recipes-main-direction-of-points.kav) | recipes | positive | the main direction of points, with `std.tensor.Tensor.eig` |
| n/a | stages | | its `require`s read the tensor itself, which is never a known value (1.8 names literals and constants of them), so they are checked only while running: see the fails row; every stage gives the same result |
