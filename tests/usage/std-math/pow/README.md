# std.math.pow

`math.pow(x, y)` is `x` to the power `y`, for `Float` or `Float32`, giving the same type; a `Float32` is worked out as a `Float` and rounded once ([14.5](../../../../docs/spec/14-standard-library/05-math.md)). It is within one unit in the last place, so cases compare with `near`.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-compound-interest](basic-compound-interest.kav) | basic | positive | 1.05 squared |
| n/a | forms | | one form, `math.pow(x, y)`: std.math has no method form of it |
| n/a | layout | | made by the tool from the other cases |
| [inputs-variable-exponent](inputs-variable-exponent.kav) | inputs | positive | the exponent from a parameter |
| [types-generic-floating](types-generic-floating.kav) | types | positive | a generic T: Floating, Float and Float32 |
| [nest-in-sum](nest-in-sum.kav) | nest | positive | two powers added |
| [chain-min](chain-min.kav) | chain | positive | pow, then min |
| [places-in-a-lambda](places-in-a-lambda.kav) | places | positive | pow in the lambda of sum |
| [mix-power-operator](mix-power-operator.kav) | mix | positive | pow beside the operator ** |
| [mix-match-guard.cases.toml](../mix-match-guard.cases.toml) | mix | positive, 1 row | the row `pow`: matched by arms with guards on the result |
| [mix-while-break.cases.toml](../mix-while-break.cases.toml) | mix | positive, 1 row | the row `pow`: in a `while` loop that ends with `break` |
| [mix-optional-field.cases.toml](../mix-optional-field.cases.toml) | mix | positive, 1 row | the row `pow`: on a record's `Float?` field, with `if let` and `??` |
| [mix-lambda-closure.cases.toml](../mix-lambda-closure.cases.toml) | mix | positive, 1 row | the row `pow`: in a lambda that keeps a copy of a local, given to `map` |
| [mix-record-method.cases.toml](../mix-record-method.cases.toml) | mix | positive, 1 row | the row `pow`: in a record's method, over a frozen list of records |
| [mix-named-defaults.cases.toml](../mix-named-defaults.cases.toml) | mix | positive, 1 row | the row `pow`: in a function with defaults, called with named arguments |
| [mix-dict-of-tuples.cases.toml](../mix-dict-of-tuples.cases.toml) | mix | positive, 1 row | the row `pow`: stored as a tuple in a dict, printed whole |
| [mix-union-payload.cases.toml](../mix-union-payload.cases.toml) | mix | positive, 1 row | the row `pow`: on a union variant's field, in a `match` arm |
| [mix-spawn-wait.cases.toml](../mix-spawn-wait.cases.toml) | mix | positive, 1 row | the row `pow`: in two spawned tasks, waited for in order |
| [mix-module-constant-example.cases.toml](../mix-module-constant-example.cases.toml) | mix | positive, 1 row | the row `pow`: in a function with an `example` that reads a module constant |
| [mix-for-continue-block.cases.toml](../mix-for-continue-block.cases.toml) | mix | positive, 1 row | the row `pow`: in a `for` loop with `continue`, inside a block whose last value is kept |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 6 rows | fractional, negative and big powers, Float32 |
| [misuse-one-argument](misuse-one-argument.kav) | misuse | negative | the exponent left out |
| n/a | fails | | gives a float for every float: out of its domain it is inf or NaN, never a panic (5.9) |
| [recipes-savings-growth](recipes-savings-growth.kav) | recipes | positive | savings at 5 percent for 10 years |
| [recipes-loan-payment](recipes-loan-payment.kav) | recipes | positive | a loan's monthly payment |
| [recipes-metabolic-rate](recipes-metabolic-rate.kav) | recipes | positive | an animal's daily energy use |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, 1 row | in a module constant and through parameters, the same value |
| [conformance: math-functions](../../../conformance/14-standard-library/math-functions.kav) | basic | conformance | already a conformance test, linked, not copied |
| [conformance: math-sqrt-and-pow-keep-float32](../../../conformance/14-standard-library/math-sqrt-and-pow-keep-float32.kav) | basic | conformance | already a conformance test, linked, not copied |
