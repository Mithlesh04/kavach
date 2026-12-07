# std.math.atanh

`math.atanh(x)` is the inverse of `tanh`, for `Float` or `Float32`, in the same type: of a number past -1 to 1 it is `NaN`, and `atanh(1.0)` is infinity ([14.5](../../../../docs/spec/14-standard-library/05-math.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-undo-tanh](basic-undo-tanh.kav) | basic | positive | atanh of tanh(0.75) |
| [conformance: math-hyperbolic-functions](../../../conformance/14-standard-library/math-hyperbolic-functions.kav) | basic | conformance | already a conformance test, linked, not copied |
| n/a | forms |  | one argument, written one way; only `abs`, `min`, `max` and `clamp` have a method form too |
| n/a | layout |  | made by the tool from the other cases |
| [inputs-parameter](inputs-parameter.kav) | inputs | positive | atanh is odd |
| [types-generic-floating.cases.toml](../types-generic-floating.cases.toml) | types | positive, 1 row | in a function generic over `Floating`, for `Float` and `Float32` |
| [nest-in-tanh](nest-in-tanh.kav) | nest | positive | atanh inside tanh |
| [chain-is-infinite](chain-is-infinite.kav) | chain | positive | atanh(1.0), then is_infinite |
| [places-module-constant.cases.toml](../places-module-constant.cases.toml) | places | positive, 1 row | in a module constant |
| [mix-for-loop.cases.toml](../mix-for-loop.cases.toml) | mix | positive, 1 row | in an `if` inside a `for` loop |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 6 rows | 0, 1, past -1 to 1, Float32 |
| [misuse-without-use](misuse-without-use.kav) | misuse | negative | math without `use std.math` |
| n/a | fails |  | a float function never panics: past its domain it gives `NaN` or an infinity, in edges.cases.toml |
| [recipes-average-correlation](recipes-average-correlation.kav) | recipes | positive | two correlations are averaged through atanh, Fisher's z, and turned back with tanh |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, 1 row | in a module constant and through parameters, the same value |
