# std.math.expm1

`math.expm1(x)` is `exp(x) - 1`, exact for an `x` near 0, where `exp(x)` would round to about 1, for `Float` or `Float32`, in the same type ([14.5](../../../../docs/spec/14-standard-library/05-math.md)). It is for the CPU only.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-small-rate](basic-small-rate.kav) | basic | positive | expm1 of a tiny rate |
| [conformance: math-logs-and-exponents](../../../conformance/14-standard-library/math-logs-and-exponents.kav) | basic | conformance | already a conformance test, linked, not copied |
| n/a | forms |  | one argument, written one way; only `abs`, `min`, `max` and `clamp` have a method form too |
| n/a | layout |  | made by the tool from the other cases |
| [inputs-expression](inputs-expression.kav) | inputs | positive | expm1 of a product |
| [types-generic-floating.cases.toml](../types-generic-floating.cases.toml) | types | positive, 1 row | in a function generic over `Floating`, for `Float` and `Float32` |
| [nest-in-log1p](nest-in-log1p.kav) | nest | positive | expm1 inside log1p |
| [chain-max](chain-max.kav) | chain | positive | expm1, then max |
| [places-module-constant.cases.toml](../places-module-constant.cases.toml) | places | positive, 1 row | in a module constant |
| [mix-for-loop.cases.toml](../mix-for-loop.cases.toml) | mix | positive, 1 row | in an `if` inside a `for` loop |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | 0, 1, far below, overflow, Float32 |
| [misuse-int-argument](misuse-int-argument.kav) | misuse | negative | an Int argument |
| n/a | fails |  | a float function never panics: past its domain it gives `NaN` or an infinity, in edges.cases.toml |
| [recipes-tiny-daily-rate](recipes-tiny-daily-rate.kav) | recipes | positive | the interest on a million at a tiny continuous daily rate, kept to the cent by expm1 |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, 1 row | in a module constant and through parameters, the same value |
