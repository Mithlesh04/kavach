# std.tensor.Tensor.count

`t.count(test) -> Int`, as for a list. Spec [14.33](../../../../docs/spec/14-standard-library/33-tensor/README.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it is covered in every category, as a stable item is, and its cases are rewritten when it changes ([format.md](../../format.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-even-numbers](basic-even-numbers.kav) | basic | positive | how many pass |
| n/a | forms | | one way to write it: the call the basic case shows |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs.cases.toml](../inputs.cases.toml) | inputs | positive, 1 row | the row `count`: a value a function gave, in a variable and an expression |
| [types.cases.toml](../types.cases.toml) | types | positive, 2 rows | the rows `count-bool`, `count-uint8`: on another item type, as each row's name says |
| [nest.cases.toml](../nest.cases.toml) | nest | positive, 1 row | the row `count`: inside another expression |
| [chain.cases.toml](../chain.cases.toml) | chain | positive, 1 row | the row `count`: its result feeds the next call |
| [places-in-a-task.cases.toml](../places-in-a-task.cases.toml) | places | positive, 1 row | the row `count`: in a spawned task, waited for |
| [places-module-constant.cases.toml](../places-module-constant.cases.toml) | places | positive, 1 row | the row `count`: worked out in a module constant |
| [mix-records-in-a-loop.cases.toml](../mix-records-in-a-loop.cases.toml) | mix | positive, 1 row | the row `count`: on a record's field in a `for` loop over a list, shown in a template |
| [mix-union-payload.cases.toml](../mix-union-payload.cases.toml) | mix | positive, 1 row | the row `count`: on a union variant's payload in a `match` arm |
| [edges.cases.toml](../edges.cases.toml) | edges | positive, 1 row | the row `count-empty`: at an edge value, as each row's name says |
| [misuse.cases.toml](../misuse.cases.toml) | misuse | negative, 1 row | the row `count`: refused when compiling, with its fix |
| n/a | fails | | it never fails: it calls the test on each number, as a list's `count` does (14.2) |
| [recipes-grades-per-student](../of-rows/recipes-grades-per-student.kav) | recipes | positive | grades per student: averages, best, top scores, passes, median, with `std.tensor.of_rows` |
| [recipes-flag-unusual-sales](../mask/recipes-flag-unusual-sales.kav) | recipes | positive | flag unusual sales, with `std.tensor.Tensor.mask` |
| [recipes-repeat-a-simulation](../random/recipes-repeat-a-simulation.kav) | recipes | positive | repeat a simulation under one seed, with `std.tensor.random` |
| n/a | stages | | it has no `require` that values known while compiling could break (7.7), so every stage gives the same result |
