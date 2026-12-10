# std.vec.Mat3.rotation_y

`Mat3.rotation_y(a) -> Mat3<T>`: turning by `a` radians around y, counterclockwise looking down it, as `Mat4`'s. Spec [14.28](../../../../docs/spec/14-standard-library/28-vec.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it is covered in every category, as a stable item is, and its cases are rewritten when it changes ([format.md](../../format.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-quarter-turn](basic-a-quarter-turn.kav) | basic | positive | a quarter turn around y |
| n/a | forms | | one way to write it: a function of the type, called on its name (14.28) |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs.cases.toml](../inputs.cases.toml) | inputs | positive, 1 row | the row `mat3-rotation-y`: a value a function gave, in a variable and an expression |
| [types.cases.toml](../types.cases.toml) | types | positive, 1 row | the row `mat3-rotation-y`: on `Float32`, `Int` and other number types, each compiled for its type |
| [nest.cases.toml](../nest.cases.toml) | nest | positive, 1 row | the row `mat3-rotation-y`: inside another expression |
| [chain.cases.toml](../chain.cases.toml) | chain | positive, 1 row | the row `mat3-rotation-y`: its result feeds the next call |
| [places-in-a-task.cases.toml](../places-in-a-task.cases.toml) | places | positive, 1 row | the row `mat3-rotation-y`: in a spawned task, waited for |
| [places-module-constant.cases.toml](../places-module-constant.cases.toml) | places | positive, 1 row | the row `mat3-rotation-y`: worked out in a module constant |
| [mix-records-loop-and-if.cases.toml](../mix-records-loop-and-if.cases.toml) | mix | positive, 1 row | the row `mat3-rotation-y`: on a record's field in a `for` loop, an `if` choosing the template printed |
| [edges.cases.toml](../edges.cases.toml) | edges | positive, 1 row | the row `mat3-rotation-y-full-turn`: at an edge value |
| [misuse.cases.toml](../misuse.cases.toml) | misuse | negative, 1 row | the row `mat3-rotation-y`: refused when compiling, with its fix |
| n/a | fails | | its numbers are `Float` or `Float32` (14.28), which never panic: a value past a float's largest is `inf` (2.1) |
| [recipes-a-sprite-placed-in-2d](../mat3-rotation-z/recipes-a-sprite-placed-in-2d.kav) | recipes | positive | a 2D sprite scaled, turned and moved by one `Mat3` |
| [stages-same-bits-native.cases.toml](../stages-same-bits-native.cases.toml) | stages | positive, 1 row | the row `mat3-rotation-y`: `Float32`s in a loop: `build` gives the bits `run` gives |
