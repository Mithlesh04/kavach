# std-vec

Usage cases for `std.vec`: vectors, matrices and quaternions over any number type. Spec [14.28](../../../docs/spec/14-standard-library/28-vec.md).

`std.vec` is experimental (spec 12.8, decision 0190), and covered in every category as a stable module is ([format.md](../format.md)); its cases are rewritten when it changes. Turns by irrational angles are checked to be within 0.000001 of the result, as the spec gives no rounding for them.

| Folder | Item | About |
|---|---|---|
| [dot](dot/README.md) | `std.vec.Vec2.dot` | the dot product |
| [length](length/README.md) | `std.vec.Vec2.length` | how long a vector is |
| [length-squared](length-squared/README.md) | `std.vec.Vec3.length_squared` | the length squared |
| [normalized](normalized/README.md) | `std.vec.Vec2.normalized` | the same direction, length 1 |
| [distance](distance/README.md) | `std.vec.Vec2.distance` | how far apart |
| [lerp](lerp/README.md) | `std.vec.Vec2.lerp` | a point part of the way |
| [cross](cross/README.md) | `std.vec.Vec3.cross` | the cross product |
| [scale](scale/README.md) | `std.vec.Vec3.scale` | part by part |
| [mat4-identity](mat4-identity/README.md) | `std.vec.Mat4.identity` | the matrix that changes nothing |
| [mat4-translation](mat4-translation/README.md) | `std.vec.Mat4.translation` | moving by a vector |
| [mat4-scaling](mat4-scaling/README.md) | `std.vec.Mat4.scaling` | scaling each axis |
| [mat4-rotation-x](mat4-rotation-x/README.md) | `std.vec.Mat4.rotation_x` | turning around x |
| [mat4-rotation-y](mat4-rotation-y/README.md) | `std.vec.Mat4.rotation_y` | turning around y |
| [mat4-rotation-z](mat4-rotation-z/README.md) | `std.vec.Mat4.rotation_z` | turning around z |
| [mat4-look-at](mat4-look-at/README.md) | `std.vec.Mat4.look_at` | a view from a point |
| [mat4-product](mat4-product/README.md) | `std.vec.Mat4.product` | one matrix after another |
| [mat4-mat3](mat4-mat3/README.md) | `std.vec.Mat4.mat3` | the turning and scaling part |
| [mat4-inverse](mat4-inverse/README.md) | `std.vec.Mat4.inverse` | the matrix that undoes, or none |
| [transposed](transposed/README.md) | `std.vec.Mat3.transposed` | rows and columns swapped |
| [mat3-determinant](mat3-determinant/README.md) | `std.vec.Mat3.determinant` | how much volume scales |
| [mat3-inverse](mat3-inverse/README.md) | `std.vec.Mat3.inverse` | the matrix that undoes |
| [quat-identity](quat-identity/README.md) | `std.vec.Quat.identity` | no rotation |
| [quat-around](quat-around/README.md) | `std.vec.Quat.around` | turning around an axis |
| [quat-rotate](quat-rotate/README.md) | `std.vec.Quat.rotate` | a vector turned |
| [quat-normalized](quat-normalized/README.md) | `std.vec.Quat.normalized` | length one again |
| [quat-matrix](quat-matrix/README.md) | `std.vec.Quat.matrix` | the rotation as a matrix |
| [mat4-perspective](mat4-perspective/README.md) | `std.vec.Mat4.perspective` | a perspective projection |
| [mat3-identity](mat3-identity/README.md) | `std.vec.Mat3.identity` | the matrix that changes nothing |
| [mat3-scaling](mat3-scaling/README.md) | `std.vec.Mat3.scaling` | scaling each axis |
| [mat3-rotation-x](mat3-rotation-x/README.md) | `std.vec.Mat3.rotation_x` | turning around x |
| [mat3-rotation-y](mat3-rotation-y/README.md) | `std.vec.Mat3.rotation_y` | turning around y |
| [mat3-rotation-z](mat3-rotation-z/README.md) | `std.vec.Mat3.rotation_z` | turning around z |
| [mat3-product](mat3-product/README.md) | `std.vec.Mat3.product` | one matrix after another |


## Tables across the items

Each row of these tables is a case of the item its `func` column names.

| Item or file | Category or dimension | Cases | About |
|---|---|---|---|
| [chain.cases.toml](chain.cases.toml) | chain | positive, 33 rows | its result feeds the next call |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 38 rows | at an edge value |
| [fails-overflow.cases.toml](fails-overflow.cases.toml) | fails | failure, 4 rows | whole numbers worked out while running overflow: a panic |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 30 rows | a value a function gave, in a variable and an expression |
| [misuse.cases.toml](misuse.cases.toml) | misuse | negative, 33 rows | refused when compiling, with its fix |
| [mix-records-loop-and-if.cases.toml](mix-records-loop-and-if.cases.toml) | mix | positive, 33 rows | on a record's field in a `for` loop, an `if` choosing the template printed |
| [nest.cases.toml](nest.cases.toml) | nest | positive, 33 rows | inside another expression |
| [places-in-a-task.cases.toml](places-in-a-task.cases.toml) | places | positive, 33 rows | in a spawned task, waited for |
| [places-module-constant.cases.toml](places-module-constant.cases.toml) | places | positive, 33 rows | worked out in a module constant |
| [stages-same-bits-native.cases.toml](stages-same-bits-native.cases.toml) | stages | positive, 33 rows | `Float32`s in a loop: `build` gives the bits `run` gives |
| [types-generic.cases.toml](types-generic.cases.toml) | types | positive, 4 rows | in a generic function bound by `Floating`, on `Float` and `Float32` |
| [types.cases.toml](types.cases.toml) | types | positive, 38 rows | on `Float32`, `Int` and other number types, each compiled for its type |
## Not covered yet

- `Mat4.perspective`: the spec gives depth from 0 to 1 but not which way the view looks, so its basic case checks only how x and y are scaled.
- `Mat3`'s `@` as an item of its own: used in other cases.
- The operators `+`, `-`, `*`, `/` and `-a`: in conformance tests ([vec-operators-work-part-by-part](../../conformance/14-standard-library/vec-operators-work-part-by-part.kav)). `Quat`'s `a * b` too ([quat-product-applies-the-right-one-first](../../conformance/14-standard-library/quat-product-applies-the-right-one-first.kav)).
