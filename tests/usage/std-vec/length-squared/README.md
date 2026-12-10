# std.vec.Vec3.length_squared

`a.length_squared()`: the length squared, with no square root; whole numbers too. Spec [14.28](../../../../docs/spec/14-standard-library/28-vec.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it is covered in every category, as a stable item is, and its cases are rewritten when it changes ([format.md](../../format.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-whole-numbers](basic-whole-numbers.kav) | basic | positive | the length squared |
| [basic-a-grid-cell](basic-a-grid-cell.kav) | basic | positive | a `Vec2<Int>` grid cell: 25 |
| n/a | forms | | one way to write it: a method call (14.28) |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs.cases.toml](../inputs.cases.toml) | inputs | positive, 1 row | the row `length-squared`: a value a function gave, in a variable and an expression |
| [types.cases.toml](../types.cases.toml) | types | positive, 2 rows | the rows `length-squared-float32`, `length-squared-int8`: on `Float32`, `Int` and other number types, each compiled for its type |
| [nest.cases.toml](../nest.cases.toml) | nest | positive, 1 row | the row `length-squared`: inside another expression |
| [chain.cases.toml](../chain.cases.toml) | chain | positive, 1 row | the row `length-squared`: its result feeds the next call |
| [places-in-a-task.cases.toml](../places-in-a-task.cases.toml) | places | positive, 1 row | the row `length-squared`: in a spawned task, waited for |
| [places-module-constant.cases.toml](../places-module-constant.cases.toml) | places | positive, 1 row | the row `length-squared`: worked out in a module constant |
| [mix-records-loop-and-if.cases.toml](../mix-records-loop-and-if.cases.toml) | mix | positive, 1 row | the row `length-squared`: on a record's field in a `for` loop, an `if` choosing the template printed |
| [edges.cases.toml](../edges.cases.toml) | edges | positive, 2 rows | the rows `length-squared-zero`, `length-squared-negative`: at an edge value |
| [misuse.cases.toml](../misuse.cases.toml) | misuse | negative, 1 row | the row `length-squared`: refused when compiling, with its fix |
| [fails-overflow.cases.toml](../fails-overflow.cases.toml) | fails | failure, 1 row | the row `length-squared`: whole numbers worked out while running overflow: a panic |
| [recipes-a-roof-panel-and-the-sun](../cross/recipes-a-roof-panel-and-the-sun.kav) | recipes | positive | a solar panel's area and facing |
| [stages-same-bits-native.cases.toml](../stages-same-bits-native.cases.toml) | stages | positive, 1 row | the row `length-squared`: `Float32`s in a loop: `build` gives the bits `run` gives |
