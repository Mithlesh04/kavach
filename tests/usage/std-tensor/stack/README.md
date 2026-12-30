# std.tensor.stack

`tensor.stack(parts: [Tensor<T>], axis: Int = 0)`: the parts, all of one shape, along a new axis. Spec [14.33](../../../../docs/spec/14-standard-library/33-tensor/README.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it is covered in every category, as a stable item is, and its cases are rewritten when it changes ([format.md](../../format.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-two-rows](basic-two-rows.kav) | basic | positive | parts along a new axis |
| [basic-the-shape-of-a-stack](basic-the-shape-of-a-stack.kav) | basic | positive | two vectors of two: shape [2, 2] |
| [forms.cases.toml](../forms.cases.toml) | forms | positive, 1 row | the row `stack-default-axis`: two ways to write it, as each row's name says |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs.cases.toml](../inputs.cases.toml) | inputs | positive, 1 row | the row `stack`: a value a function gave, in a variable and an expression |
| [types.cases.toml](../types.cases.toml) | types | positive, 2 rows | the rows `stack-float32`, `stack-bool`: on another item type, as each row's name says |
| [nest.cases.toml](../nest.cases.toml) | nest | positive, 1 row | the row `stack`: inside another expression |
| [chain.cases.toml](../chain.cases.toml) | chain | positive, 1 row | the row `stack`: its result feeds the next call |
| [places-in-a-task.cases.toml](../places-in-a-task.cases.toml) | places | positive, 1 row | the row `stack`: in a spawned task, waited for |
| [places-module-constant.cases.toml](../places-module-constant.cases.toml) | places | positive, 1 row | the row `stack`: worked out in a module constant |
| [mix-records-in-a-loop.cases.toml](../mix-records-in-a-loop.cases.toml) | mix | positive, 1 row | the row `stack`: on a record's field in a `for` loop over a list, shown in a template |
| [mix-union-payload.cases.toml](../mix-union-payload.cases.toml) | mix | positive, 1 row | the row `stack`: on a union variant's payload in a `match` arm |
| [edges.cases.toml](../edges.cases.toml) | edges | positive, 2 rows | the rows `stack-one-part`, `stack-last-axis`: at an edge value, as each row's name says |
| [misuse.cases.toml](../misuse.cases.toml) | misuse | negative, 1 row | the row `stack`: refused when compiling, with its fix |
| [fails.cases.toml](../fails.cases.toml) | fails | failure, 1 row | the row `stack`: a value worked out while running breaks its contract or a shape rule: a panic |
| [recipes-fit-a-line](../solve/recipes-fit-a-line.kav) | recipes | positive | fit a line by least squares, with `std.tensor.Tensor.solve` |
| [recipes-shuffle-into-batches](../random-from/recipes-shuffle-into-batches.kav) | recipes | positive | shuffle a dataset into batches, with `std.tensor.random_from` |
| n/a | stages | | its `require`s read the tensor itself, which is never a known value (1.8 names literals and constants of them), so they are checked only while running: see the fails row; every stage gives the same result |
