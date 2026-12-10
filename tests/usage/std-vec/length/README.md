# std.vec.Vec2.length

`a.length()`: how long it is; needs `Float` or `Float32` parts. Spec [14.28](../../../../docs/spec/14-standard-library/28-vec.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it is covered in every category, as a stable item is, and its cases are rewritten when it changes ([format.md](../../format.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-six-and-eight](basic-six-and-eight.kav) | basic | positive | how long a vector is |
| [basic-a-point-in-space](basic-a-point-in-space.kav) | basic | positive | a `Vec3`: (3, 4, 0) is 5 long |
| n/a | forms | | one way to write it: a method call (14.28) |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs.cases.toml](../inputs.cases.toml) | inputs | positive, 1 row | the row `length`: a value a function gave, in a variable and an expression |
| [types-generic.cases.toml](../types-generic.cases.toml) | types | positive, 1 row | the row `length`: in a generic function bound by `Floating`, on `Float` and `Float32` |
| [types.cases.toml](../types.cases.toml) | types | positive, 1 row | the row `length`: on `Float32`, `Int` and other number types, each compiled for its type |
| [nest.cases.toml](../nest.cases.toml) | nest | positive, 1 row | the row `length`: inside another expression |
| [chain.cases.toml](../chain.cases.toml) | chain | positive, 1 row | the row `length`: its result feeds the next call |
| [places-in-a-task.cases.toml](../places-in-a-task.cases.toml) | places | positive, 1 row | the row `length`: in a spawned task, waited for |
| [places-module-constant.cases.toml](../places-module-constant.cases.toml) | places | positive, 1 row | the row `length`: worked out in a module constant |
| [mix-records-loop-and-if.cases.toml](../mix-records-loop-and-if.cases.toml) | mix | positive, 1 row | the row `length`: on a record's field in a `for` loop, an `if` choosing the template printed |
| [edges.cases.toml](../edges.cases.toml) | edges | positive, 2 rows | the rows `length-zero`, `length-negative-parts`: at an edge value |
| [misuse.cases.toml](../misuse.cases.toml) | misuse | negative, 1 row | the row `length`: refused when compiling, with its fix |
| n/a | fails | | its numbers are `Float` or `Float32` (14.28), which never panic: a value past a float's largest is `inf` (2.1) |
| [recipes-a-roof-panel-and-the-sun](../cross/recipes-a-roof-panel-and-the-sun.kav) | recipes | positive | a solar panel's area and facing |
| [stages-same-bits-native.cases.toml](../stages-same-bits-native.cases.toml) | stages | positive, 1 row | the row `length`: `Float32`s in a loop: `build` gives the bits `run` gives |
