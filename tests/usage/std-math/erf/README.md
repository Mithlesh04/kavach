# std.math.erf

`math.erf(x)` is the error function, `1 - erfc(x)`, from -1 to 1, for `Float` or `Float32`, in the same type: `erf(0.0)` is `0.0` ([14.5](../../../../docs/spec/14-standard-library/05-math.md)). It is for the CPU only.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-zero](basic-zero.kav) | basic | positive | erf of 0.0 |
| [conformance: math-logs-and-exponents](../../../conformance/14-standard-library/math-logs-and-exponents.kav) | basic | conformance | already a conformance test, linked, not copied |
| n/a | forms |  | one argument, written one way; only `abs`, `min`, `max` and `clamp` have a method form too |
| n/a | layout |  | made by the tool from the other cases |
| [inputs-expression](inputs-expression.kav) | inputs | positive | erf of a quotient |
| [types-generic-floating.cases.toml](../types-generic-floating.cases.toml) | types | positive, 1 row | in a function generic over `Floating`, for `Float` and `Float32` |
| [nest-in-sum](nest-in-sum.kav) | nest | positive | erf plus erfc |
| [chain-abs](chain-abs.kav) | chain | positive | erf, then abs |
| [places-module-constant.cases.toml](../places-module-constant.cases.toml) | places | positive, 1 row | in a module constant |
| [mix-for-loop.cases.toml](../mix-for-loop.cases.toml) | mix | positive, 1 row | in an `if` inside a `for` loop |
| [mix-match-guard.cases.toml](../mix-match-guard.cases.toml) | mix | positive, 1 row | the row `erf`: matched by arms with guards on the result |
| [mix-while-break.cases.toml](../mix-while-break.cases.toml) | mix | positive, 1 row | the row `erf`: in a `while` loop that ends with `break` |
| [mix-optional-field.cases.toml](../mix-optional-field.cases.toml) | mix | positive, 1 row | the row `erf`: on a record's `Float?` field, with `if let` and `??` |
| [mix-lambda-closure.cases.toml](../mix-lambda-closure.cases.toml) | mix | positive, 1 row | the row `erf`: in a lambda that keeps a copy of a local, given to `map` |
| [mix-record-method.cases.toml](../mix-record-method.cases.toml) | mix | positive, 1 row | the row `erf`: in a record's method, over a frozen list of records |
| [mix-named-defaults.cases.toml](../mix-named-defaults.cases.toml) | mix | positive, 1 row | the row `erf`: in a function with defaults, called with named arguments |
| [mix-dict-of-tuples.cases.toml](../mix-dict-of-tuples.cases.toml) | mix | positive, 1 row | the row `erf`: stored as a tuple in a dict, printed whole |
| [mix-union-payload.cases.toml](../mix-union-payload.cases.toml) | mix | positive, 1 row | the row `erf`: on a union variant's field, in a `match` arm |
| [mix-spawn-wait.cases.toml](../mix-spawn-wait.cases.toml) | mix | positive, 1 row | the row `erf`: in two spawned tasks, waited for in order |
| [mix-module-constant-example.cases.toml](../mix-module-constant-example.cases.toml) | mix | positive, 1 row | the row `erf`: in a function with an `example` that reads a module constant |
| [mix-for-continue-block.cases.toml](../mix-for-continue-block.cases.toml) | mix | positive, 1 row | the row `erf`: in a `for` loop with `continue`, inside a block whose last value is kept |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | far out, 1, Float32 |
| [misuse-without-use](misuse-without-use.kav) | misuse | negative | math without `use std.math` |
| n/a | fails |  | a float function never panics: past its domain it gives `NaN` or an infinity, in edges.cases.toml |
| [recipes-within-tolerance](recipes-within-tolerance.kav) | recipes | positive | the share of parts within 3 mm of the target, when their sizes spread normally by 2 mm |
| [recipes-share-within-range](recipes-share-within-range.kav) | recipes | positive | the share of values within a range |
| [recipes-percentile-rank](recipes-percentile-rank.kav) | recipes | positive | a student's percentile rank |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, 1 row | in a module constant and through parameters, the same value |
