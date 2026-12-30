# std.tensor.from_bytes

`tensor.from_bytes<T: Number>(b: Bytes, shape: [Int]) -> Tensor<T>`: the little-endian numbers in `b`. Spec [14.33](../../../../docs/spec/14-standard-library/33-tensor/README.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it is covered in every category, as a stable item is, and its cases are rewritten when it changes ([format.md](../../format.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-two-int32s](basic-two-int32s.kav) | basic | positive | numbers stored as bytes |
| [forms.cases.toml](../forms.cases.toml) | forms | positive, 1 row | the row `from-bytes`: two ways to write it, as each row's name says |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs.cases.toml](../inputs.cases.toml) | inputs | positive, 1 row | the row `from-bytes`: a value a function gave, in a variable and an expression |
| [types.cases.toml](../types.cases.toml) | types | positive, 10 rows | the rows `from-bytes-int8`, `from-bytes-uint8`, `from-bytes-int16`, `from-bytes-uint16`, `from-bytes-int32`, `from-bytes-uint32`, `from-bytes-int`, `from-bytes-uint64`, `from-bytes-float32`, `from-bytes-float`: on another item type, as each row's name says |
| [nest.cases.toml](../nest.cases.toml) | nest | positive, 1 row | the row `from-bytes`: inside another expression |
| [chain.cases.toml](../chain.cases.toml) | chain | positive, 1 row | the row `from-bytes`: its result feeds the next call |
| [places-in-a-task.cases.toml](../places-in-a-task.cases.toml) | places | positive, 1 row | the row `from-bytes`: in a spawned task, waited for |
| [places-module-constant.cases.toml](../places-module-constant.cases.toml) | places | positive, 1 row | the row `from-bytes`: worked out in a module constant |
| [mix-records-in-a-loop.cases.toml](../mix-records-in-a-loop.cases.toml) | mix | positive, 1 row | the row `from-bytes`: on a record's field in a `for` loop over a list, shown in a template |
| [mix-union-payload.cases.toml](../mix-union-payload.cases.toml) | mix | positive, 1 row | the row `from-bytes`: on a union variant's payload in a `match` arm |
| [edges.cases.toml](../edges.cases.toml) | edges | positive, 2 rows | the rows `from-bytes-empty`, `from-bytes-no-dimensions`: at an edge value, as each row's name says |
| [misuse.cases.toml](../misuse.cases.toml) | misuse | negative, 1 row | the row `from-bytes`: refused when compiling, with its fix |
| [fails.cases.toml](../fails.cases.toml) | fails | failure, 1 row | the row `from-bytes`: a value worked out while running breaks its contract or a shape rule: a panic |
| [recipes-brighten-an-image](../clamp/recipes-brighten-an-image.kav) | recipes | positive | brighten an 8-bit image, with `std.tensor.Tensor.clamp` |
| n/a | stages | | its `require`s read the tensor itself, which is never a known value (1.8 names literals and constants of them), so they are checked only while running: see the fails row; every stage gives the same result |
