# std.math.acos

`math.acos(x)` is the angle, in radians, whose cosine is `x`, for `Float` or `Float32`, in the same type; of a number past -1 to 1 it is `NaN` ([14.5](../../../../docs/spec/14-standard-library/05-math.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-half](basic-half.kav) | basic | positive | acos of 0.5 |
| [conformance: math-angles-exp-and-ln](../../../conformance/14-standard-library/math-angles-exp-and-ln.kav) | basic | conformance | already a conformance test, linked, not copied |
| n/a | forms |  | one argument, written one way; only `abs`, `min`, `max` and `clamp` have a method form too |
| n/a | layout |  | made by the tool from the other cases |
| [inputs-expression](inputs-expression.kav) | inputs | positive | acos of a dot product |
| [types-generic-floating.cases.toml](../types-generic-floating.cases.toml) | types | positive, 1 row | in a function generic over `Floating`, for `Float` and `Float32` |
| [nest-in-difference](nest-in-difference.kav) | nest | positive | acos plus asin |
| [chain-is-nan](chain-is-nan.kav) | chain | positive | acos, then is_nan |
| [places-module-constant.cases.toml](../places-module-constant.cases.toml) | places | positive, 1 row | in a module constant |
| [mix-for-loop.cases.toml](../mix-for-loop.cases.toml) | mix | positive, 1 row | in an `if` inside a `for` loop |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | 1, -1, 0, past 1, Float32 |
| [conformance: math-out-of-domain-gives-nan](../../../conformance/14-standard-library/math-out-of-domain-gives-nan.kav) | edges | conformance | already a conformance test, linked, not copied |
| [misuse-without-use](misuse-without-use.kav) | misuse | negative | math without `use std.math` |
| n/a | fails |  | a float function never panics: past its domain it gives `NaN` or an infinity, in edges.cases.toml |
| [recipes-angle-between](recipes-angle-between.kav) | recipes | positive | the angle between two arrows, in whole degrees, from their dot product and lengths |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, 1 row | in a module constant and through parameters, the same value |
