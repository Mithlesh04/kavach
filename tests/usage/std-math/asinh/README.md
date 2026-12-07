# std.math.asinh

`math.asinh(x)` is the inverse of `sinh`, for `Float` or `Float32`, in the same type: `asinh(sinh(1.0))` is `1.0` ([14.5](../../../../docs/spec/14-standard-library/05-math.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-undo-sinh](basic-undo-sinh.kav) | basic | positive | asinh of sinh(2.0) |
| [conformance: math-hyperbolic-functions](../../../conformance/14-standard-library/math-hyperbolic-functions.kav) | basic | conformance | already a conformance test, linked, not copied |
| n/a | forms |  | one argument, written one way; only `abs`, `min`, `max` and `clamp` have a method form too |
| n/a | layout |  | made by the tool from the other cases |
| [inputs-parameter](inputs-parameter.kav) | inputs | positive | a negative number from a parameter |
| [types-generic-floating.cases.toml](../types-generic-floating.cases.toml) | types | positive, 1 row | in a function generic over `Floating`, for `Float` and `Float32` |
| [nest-in-sinh](nest-in-sinh.kav) | nest | positive | asinh inside sinh |
| [chain-abs](chain-abs.kav) | chain | positive | asinh, then abs |
| [places-module-constant.cases.toml](../places-module-constant.cases.toml) | places | positive, 1 row | in a module constant |
| [mix-for-loop.cases.toml](../mix-for-loop.cases.toml) | mix | positive, 1 row | in an `if` inside a `for` loop |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | zero, huge, tiny, Float32 |
| [misuse-two-arguments](misuse-two-arguments.kav) | misuse | negative | two arguments |
| n/a | fails |  | a float function never panics: past its domain it gives `NaN` or an infinity, in edges.cases.toml |
| [recipes-signed-scale](recipes-signed-scale.kav) | recipes | positive | asinh squeezes readings of both signs onto a small scale, the same size either way |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, 1 row | in a module constant and through parameters, the same value |
