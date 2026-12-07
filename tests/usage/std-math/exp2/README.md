# std.math.exp2

`math.exp2(x)` is 2 to the power `x`, for `Float` or `Float32`, in the same type: `exp2(10.0)` is `1024.0` ([14.5](../../../../docs/spec/14-standard-library/05-math.md)). A result past the type's largest is `inf` (2.1).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-power-of-two](basic-power-of-two.kav) | basic | positive | exp2 of 10.0 |
| [conformance: math-logs-and-exponents](../../../conformance/14-standard-library/math-logs-and-exponents.kav) | basic | conformance | already a conformance test, linked, not copied |
| n/a | forms |  | one argument, written one way; only `abs`, `min`, `max` and `clamp` have a method form too |
| n/a | layout |  | made by the tool from the other cases |
| [inputs-expression](inputs-expression.kav) | inputs | positive | exp2 of a quotient |
| [types-generic-floating.cases.toml](../types-generic-floating.cases.toml) | types | positive, 1 row | in a function generic over `Floating`, for `Float` and `Float32` |
| [nest-in-log2](nest-in-log2.kav) | nest | positive | exp2 inside log2 |
| [chain-min](chain-min.kav) | chain | positive | exp2, then min |
| [places-module-constant.cases.toml](../places-module-constant.cases.toml) | places | positive, 1 row | in a module constant |
| [mix-for-loop.cases.toml](../mix-for-loop.cases.toml) | mix | positive, 1 row | in an `if` inside a `for` loop |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | 0, -1, overflow, Float32 |
| [misuse-int-argument](misuse-int-argument.kav) | misuse | negative | an Int argument |
| n/a | fails |  | a float function never panics: past its domain it gives `NaN` or an infinity, in edges.cases.toml |
| [recipes-backoff](recipes-backoff.kav) | recipes | positive | the waits before each retry double, and are capped at 10 seconds |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, 1 row | in a module constant and through parameters, the same value |
