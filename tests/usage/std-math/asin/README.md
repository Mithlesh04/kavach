# std.math.asin

`math.asin(x)` is the angle, in radians, whose sine is `x`, for `Float` or `Float32`, in the same type; of a number past -1 to 1 it is `NaN` ([14.5](../../../../docs/spec/14-standard-library/05-math.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-half](basic-half.kav) | basic | positive | asin of 0.5 |
| n/a | forms |  | one argument, written one way; only `abs`, `min`, `max` and `clamp` have a method form too |
| n/a | layout |  | made by the tool from the other cases |
| [inputs-expression](inputs-expression.kav) | inputs | positive | asin of a quotient |
| [types-generic-floating.cases.toml](../types-generic-floating.cases.toml) | types | positive, 1 row | in a function generic over `Floating`, for `Float` and `Float32` |
| [nest-in-to-degrees](nest-in-to-degrees.kav) | nest | positive | asin inside to_degrees |
| [chain-is-nan](chain-is-nan.kav) | chain | positive | asin, then is_nan |
| [places-module-constant.cases.toml](../places-module-constant.cases.toml) | places | positive, 1 row | in a module constant |
| [mix-for-loop.cases.toml](../mix-for-loop.cases.toml) | mix | positive, 1 row | in an `if` inside a `for` loop |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 6 rows | zero, -1, past -1 to 1, Float32 |
| [conformance: math-out-of-domain-gives-nan](../../../conformance/14-standard-library/math-out-of-domain-gives-nan.kav) | edges | conformance | already a conformance test, linked, not copied |
| [misuse-int-argument](misuse-int-argument.kav) | misuse | negative | an Int argument |
| n/a | fails |  | a float function never panics: past its domain it gives `NaN` or an infinity, in edges.cases.toml |
| [recipes-ramp-degrees](recipes-ramp-degrees.kav) | recipes | positive | a ramp's angle in whole degrees from its height and length; a height past the length is no ramp |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, 1 row | in a module constant and through parameters, the same value |
