# std.vec.Vec2.normalized

`a.normalized()`: the same direction with length 1; a vector of length 0 stays as it is. Spec [14.28](../../../../docs/spec/14-standard-library/28-vec.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it is covered in every category, as a stable item is, and its cases are rewritten when it changes ([format.md](../../format.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-straight-up](basic-straight-up.kav) | basic | positive | the same direction, length 1 |
| n/a | forms | | one way to write it: a method call (14.28) |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs.cases.toml](../inputs.cases.toml) | inputs | positive, 1 row | the row `normalized`: a value a function gave, in a variable and an expression |
| [types-generic.cases.toml](../types-generic.cases.toml) | types | positive, 1 row | the row `normalized`: in a generic function bound by `Floating`, on `Float` and `Float32` |
| [types.cases.toml](../types.cases.toml) | types | positive, 1 row | the row `normalized`: on `Float32`, `Int` and other number types, each compiled for its type |
| [nest.cases.toml](../nest.cases.toml) | nest | positive, 1 row | the row `normalized`: inside another expression |
| [chain.cases.toml](../chain.cases.toml) | chain | positive, 1 row | the row `normalized`: its result feeds the next call |
| [places-in-a-task.cases.toml](../places-in-a-task.cases.toml) | places | positive, 1 row | the row `normalized`: in a spawned task, waited for |
| [places-module-constant.cases.toml](../places-module-constant.cases.toml) | places | positive, 1 row | the row `normalized`: worked out in a module constant |
| [mix-records-loop-and-if.cases.toml](../mix-records-loop-and-if.cases.toml) | mix | positive, 1 row | the row `normalized`: on a record's field in a `for` loop, an `if` choosing the template printed |
| [edges.cases.toml](../edges.cases.toml) | edges | positive, 2 rows | the rows `normalized-zero`, `normalized-length-one`: at an edge value |
| [misuse.cases.toml](../misuse.cases.toml) | misuse | negative, 1 row | the row `normalized`: refused when compiling, with its fix |
| n/a | fails | | its numbers are `Float` or `Float32` (14.28), which never panic: a value past a float's largest is `inf` (2.1) |
| [recipes-normals-for-lighting](../mat4-mat3/recipes-normals-for-lighting.kav) | recipes | positive | normals of a moved, scaled model, lit |
| [recipes-a-roof-panel-and-the-sun](../cross/recipes-a-roof-panel-and-the-sun.kav) | recipes | positive | a solar panel's area and facing |
| [stages-same-bits-native.cases.toml](../stages-same-bits-native.cases.toml) | stages | positive, 1 row | the row `normalized`: `Float32`s in a loop: `build` gives the bits `run` gives |
