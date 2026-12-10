# std.vec.Mat4.inverse

`m.inverse()`: the matrix that undoes `m`, or `none` when its determinant is 0, as `Mat3`'s. `Mat4.translation(v).inverse()` is `Mat4.translation(-v)`. Spec [14.28](../../../../docs/spec/14-standard-library/28-vec.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it is covered in every category, as a stable item is, and its cases are rewritten when it changes ([format.md](../../format.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-undoes-a-translation](basic-undoes-a-translation.kav) | basic | positive | the inverse of a translation is the translation by `-v` |
| [basic-none-when-flat](basic-none-when-flat.kav) | basic | positive | a scaling by 0 has no inverse: `none` |
| n/a | forms | | one way to write it: a method call (14.28) |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs.cases.toml](../inputs.cases.toml) | inputs | positive, 1 row | the row `mat4-inverse`: a value a function gave, in a variable and an expression |
| [types.cases.toml](../types.cases.toml) | types | positive, 1 row | the row `mat4-inverse`: on `Float32`, `Int` and other number types, each compiled for its type |
| [nest.cases.toml](../nest.cases.toml) | nest | positive, 1 row | the row `mat4-inverse`: inside another expression |
| [chain.cases.toml](../chain.cases.toml) | chain | positive, 1 row | the row `mat4-inverse`: its result feeds the next call |
| [places-in-a-task.cases.toml](../places-in-a-task.cases.toml) | places | positive, 1 row | the row `mat4-inverse`: in a spawned task, waited for |
| [places-module-constant.cases.toml](../places-module-constant.cases.toml) | places | positive, 1 row | the row `mat4-inverse`: worked out in a module constant |
| [mix-records-loop-and-if.cases.toml](../mix-records-loop-and-if.cases.toml) | mix | positive, 1 row | the row `mat4-inverse`: on a record's field in a `for` loop, an `if` choosing the template printed |
| [edges.cases.toml](../edges.cases.toml) | edges | positive, 1 row | the row `mat4-inverse-all-zero`: at an edge value |
| [misuse.cases.toml](../misuse.cases.toml) | misuse | negative, 1 row | the row `mat4-inverse`: refused when compiling, with its fix |
| n/a | fails | | a matrix with no inverse gives `none`, not a failure (14.28): in edges.cases.toml |
| [recipes-which-points-are-on-screen](../mat4-perspective/recipes-which-points-are-on-screen.kav) | recipes | positive | which points a camera shows on screen |
| [stages-same-bits-native.cases.toml](../stages-same-bits-native.cases.toml) | stages | positive, 1 row | the row `mat4-inverse`: `Float32`s in a loop: `build` gives the bits `run` gives |
