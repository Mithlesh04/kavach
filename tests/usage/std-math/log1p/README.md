# std.math.log1p

`math.log1p(x)` is `ln(1 + x)`, exact for an `x` near 0, where `1 + x` would lose its digits, for `Float` or `Float32`, in the same type: `log1p(1e-20)` is `1e-20` ([14.5](../../../../docs/spec/14-standard-library/05-math.md)). It is for the CPU only.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-small-rate](basic-small-rate.kav) | basic | positive | log1p of a tiny rate |
| n/a | forms | | one form, `math.log1p(x)`: std.math has no method form of it |
| n/a | layout | | made by the tool from the other cases |
| [inputs-call-result](inputs-call-result.kav) | inputs | positive | log1p of a growth rate |
| [types-generic-floating](types-generic-floating.kav) | types | positive | a generic T: Floating, Float and Float32 |
| [nest-in-expm1](nest-in-expm1.kav) | nest | positive | log1p inside expm1 |
| [chain-is-infinite](chain-is-infinite.kav) | chain | positive | log1p of -1, then is_infinite |
| [places-in-a-lambda](places-in-a-lambda.kav) | places | positive | log1p in the lambda of sum |
| [mix-while-loop](mix-while-loop.kav) | mix | positive | log1p in a while loop's test |
| [mix-match-guard.cases.toml](../mix-match-guard.cases.toml) | mix | positive, 1 row | the row `log1p`: matched by arms with guards on the result |
| [mix-while-break.cases.toml](../mix-while-break.cases.toml) | mix | positive, 1 row | the row `log1p`: in a `while` loop that ends with `break` |
| [mix-optional-field.cases.toml](../mix-optional-field.cases.toml) | mix | positive, 1 row | the row `log1p`: on a record's `Float?` field, with `if let` and `??` |
| [mix-lambda-closure.cases.toml](../mix-lambda-closure.cases.toml) | mix | positive, 1 row | the row `log1p`: in a lambda that keeps a copy of a local, given to `map` |
| [mix-record-method.cases.toml](../mix-record-method.cases.toml) | mix | positive, 1 row | the row `log1p`: in a record's method, over a frozen list of records |
| [mix-named-defaults.cases.toml](../mix-named-defaults.cases.toml) | mix | positive, 1 row | the row `log1p`: in a function with defaults, called with named arguments |
| [mix-dict-of-tuples.cases.toml](../mix-dict-of-tuples.cases.toml) | mix | positive, 1 row | the row `log1p`: stored as a tuple in a dict, printed whole |
| [mix-union-payload.cases.toml](../mix-union-payload.cases.toml) | mix | positive, 1 row | the row `log1p`: on a union variant's field, in a `match` arm |
| [mix-spawn-wait.cases.toml](../mix-spawn-wait.cases.toml) | mix | positive, 1 row | the row `log1p`: in two spawned tasks, waited for in order |
| [mix-module-constant-example.cases.toml](../mix-module-constant-example.cases.toml) | mix | positive, 1 row | the row `log1p`: in a function with an `example` that reads a module constant |
| [mix-for-continue-block.cases.toml](../mix-for-continue-block.cases.toml) | mix | positive, 1 row | the row `log1p`: in a `for` loop with `continue`, inside a block whose last value is kept |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | 0, e - 1, -1, below -1, Float32 |
| [misuse-decimal-rate](misuse-decimal-rate.kav) | misuse | negative | a Decimal argument |
| n/a | fails | | gives a float for every float: out of its domain it is inf or NaN, never a panic (5.9) |
| [recipes-continuous-rate](recipes-continuous-rate.kav) | recipes | positive | the continuous rate of 5 percent a year |
| [recipes-log-scale-bars](recipes-log-scale-bars.kav) | recipes | positive | bars on a log scale |
| [recipes-doubling-days](recipes-doubling-days.kav) | recipes | positive | the days a small rate takes to double |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, 1 row | in a module constant and through parameters, the same value |
| [conformance: math-logs-and-exponents](../../../conformance/14-standard-library/math-logs-and-exponents.kav) | basic | conformance | already a conformance test, linked, not copied |
| [conformance: gpu-fn-has-no-log1p](../../../conformance/15-gpu/gpu-fn-has-no-log1p.kav) | basic | conformance | already a conformance test, linked, not copied |
