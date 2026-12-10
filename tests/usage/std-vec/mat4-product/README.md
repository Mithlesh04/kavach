# std.vec.Mat4.product

`a.product(b)`: `b` then `a`, so `a.product(b) @ v` is `a @ (b @ v)`. Spec [14.28](../../../../docs/spec/14-standard-library/28-vec.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it is covered in every category, as a stable item is, and its cases are rewritten when it changes ([format.md](../../format.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-scale-then-move](basic-scale-then-move.kav) | basic | positive | one matrix after another |
| [basic-same-as-one-after-another](basic-same-as-one-after-another.kav) | basic | positive | `a.product(b) @ v` is `a @ (b @ v)` |
| n/a | forms | | one way to write it: a method call (14.28) |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs.cases.toml](../inputs.cases.toml) | inputs | positive, 1 row | the row `mat4-product`: a value a function gave, in a variable and an expression |
| [types.cases.toml](../types.cases.toml) | types | positive, 1 row | the row `mat4-product`: on `Float32`, `Int` and other number types, each compiled for its type |
| [nest.cases.toml](../nest.cases.toml) | nest | positive, 1 row | the row `mat4-product`: inside another expression |
| [chain.cases.toml](../chain.cases.toml) | chain | positive, 1 row | the row `mat4-product`: its result feeds the next call |
| [places-in-a-task.cases.toml](../places-in-a-task.cases.toml) | places | positive, 1 row | the row `mat4-product`: in a spawned task, waited for |
| [places-module-constant.cases.toml](../places-module-constant.cases.toml) | places | positive, 1 row | the row `mat4-product`: worked out in a module constant |
| [mix-records-loop-and-if.cases.toml](../mix-records-loop-and-if.cases.toml) | mix | positive, 1 row | the row `mat4-product`: on a record's field in a `for` loop, an `if` choosing the template printed |
| [edges.cases.toml](../edges.cases.toml) | edges | positive, 1 row | the row `mat4-product-identity`: at an edge value |
| [misuse.cases.toml](../misuse.cases.toml) | misuse | negative, 1 row | the row `mat4-product`: refused when compiling, with its fix |
| n/a | fails | | its numbers are `Float` or `Float32` (14.28), which never panic: a value past a float's largest is `inf` (2.1) |
| [recipes-posts-on-the-line-of-sight](../mat4-look-at/recipes-posts-on-the-line-of-sight.kav) | recipes | positive | posts on a camera's line of sight |
| [recipes-normals-for-lighting](../mat4-mat3/recipes-normals-for-lighting.kav) | recipes | positive | normals of a moved, scaled model, lit |
| [recipes-which-points-are-on-screen](../mat4-perspective/recipes-which-points-are-on-screen.kav) | recipes | positive | which points a camera shows on screen |
| [stages-same-bits-native.cases.toml](../stages-same-bits-native.cases.toml) | stages | positive, 1 row | the row `mat4-product`: `Float32`s in a loop: `build` gives the bits `run` gives |
