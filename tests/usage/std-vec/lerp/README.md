# std.vec.Vec2.lerp

`a.lerp(b, t)`: the point `t` of the way from `a` to `b`. Spec [14.28](../../../../docs/spec/14-standard-library/28-vec.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it is covered in every category, as a stable item is, and its cases are rewritten when it changes ([format.md](../../format.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-quarter-of-the-way](basic-a-quarter-of-the-way.kav) | basic | positive | a point part of the way |
| n/a | forms | | one way to write it: a method call (14.28) |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs.cases.toml](../inputs.cases.toml) | inputs | positive, 1 row | the row `lerp`: a value a function gave, in a variable and an expression |
| [types-generic.cases.toml](../types-generic.cases.toml) | types | positive, 1 row | the row `lerp`: in a generic function bound by `Floating`, on `Float` and `Float32` |
| [types.cases.toml](../types.cases.toml) | types | positive, 1 row | the row `lerp`: on `Float32`, `Int` and other number types, each compiled for its type |
| [nest.cases.toml](../nest.cases.toml) | nest | positive, 1 row | the row `lerp`: inside another expression |
| [chain.cases.toml](../chain.cases.toml) | chain | positive, 1 row | the row `lerp`: its result feeds the next call |
| [places-in-a-task.cases.toml](../places-in-a-task.cases.toml) | places | positive, 1 row | the row `lerp`: in a spawned task, waited for |
| [places-module-constant.cases.toml](../places-module-constant.cases.toml) | places | positive, 1 row | the row `lerp`: worked out in a module constant |
| [mix-records-loop-and-if.cases.toml](../mix-records-loop-and-if.cases.toml) | mix | positive, 1 row | the row `lerp`: on a record's field in a `for` loop, an `if` choosing the template printed |
| [edges.cases.toml](../edges.cases.toml) | edges | positive, 2 rows | the rows `lerp-at-0`, `lerp-at-1`: at an edge value |
| [misuse.cases.toml](../misuse.cases.toml) | misuse | negative, 1 row | the row `lerp`: refused when compiling, with its fix |
| n/a | fails | | its numbers are `Float` or `Float32` (14.28), which never panic: a value past a float's largest is `inf` (2.1) |
| [recipes-a-drone-closes-in-on-its-pad](recipes-a-drone-closes-in-on-its-pad.kav) | recipes | positive | a drone flies half the way each step |
| [stages-same-bits-native.cases.toml](../stages-same-bits-native.cases.toml) | stages | positive, 1 row | the row `lerp`: `Float32`s in a loop: `build` gives the bits `run` gives |
