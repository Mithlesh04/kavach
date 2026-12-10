# std.math.trunc

`math.trunc(x)` is `x` with its digits after the point dropped, toward zero, for `Float` or `Float32`, in the same type, exact: `trunc(-2.7)` is `-2.0` ([14.5](../../../../docs/spec/14-standard-library/05-math.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-whole-hours](basic-whole-hours.kav) | basic | positive | trunc of 9.99 |
| n/a | forms | | one form, `math.trunc(x)`: std.math has no method form of it |
| n/a | layout | | made by the tool from the other cases |
| [inputs-call-result](inputs-call-result.kav) | inputs | positive | trunc of a negative call result |
| [types-generic-floating](types-generic-floating.kav) | types | positive | a generic T: Floating, Float and Float32 |
| [nest-whole-and-part](nest-whole-and-part.kav) | nest | positive | trunc inside a subtraction |
| [chain-abs](chain-abs.kav) | chain | positive | trunc, then abs |
| [places-in-a-lambda](places-in-a-lambda.kav) | places | positive | trunc inside a lambda |
| [mix-chained-comparison](mix-chained-comparison.kav) | mix | positive | trunc in a chained comparison |
| [mix-match-guard.cases.toml](../mix-match-guard.cases.toml) | mix | positive, 1 row | the row `trunc`: matched by arms with guards on the result |
| [mix-while-break.cases.toml](../mix-while-break.cases.toml) | mix | positive, 1 row | the row `trunc`: in a `while` loop that ends with `break` |
| [mix-optional-field.cases.toml](../mix-optional-field.cases.toml) | mix | positive, 1 row | the row `trunc`: on a record's `Float?` field, with `if let` and `??` |
| [mix-lambda-closure.cases.toml](../mix-lambda-closure.cases.toml) | mix | positive, 1 row | the row `trunc`: in a lambda that keeps a copy of a local, given to `map` |
| [mix-record-method.cases.toml](../mix-record-method.cases.toml) | mix | positive, 1 row | the row `trunc`: in a record's method, over a frozen list of records |
| [mix-named-defaults.cases.toml](../mix-named-defaults.cases.toml) | mix | positive, 1 row | the row `trunc`: in a function with defaults, called with named arguments |
| [mix-dict-of-tuples.cases.toml](../mix-dict-of-tuples.cases.toml) | mix | positive, 1 row | the row `trunc`: stored as a tuple in a dict, printed whole |
| [mix-union-payload.cases.toml](../mix-union-payload.cases.toml) | mix | positive, 1 row | the row `trunc`: on a union variant's field, in a `match` arm |
| [mix-spawn-wait.cases.toml](../mix-spawn-wait.cases.toml) | mix | positive, 1 row | the row `trunc`: in two spawned tasks, waited for in order |
| [mix-module-constant-example.cases.toml](../mix-module-constant-example.cases.toml) | mix | positive, 1 row | the row `trunc`: in a function with an `example` that reads a module constant |
| [mix-for-continue-block.cases.toml](../mix-for-continue-block.cases.toml) | mix | positive, 1 row | the row `trunc`: in a `for` loop with `continue`, inside a block whose last value is kept |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 7 rows | halves, whole, infinities, NaN, Float32 |
| [misuse-int-result](misuse-int-result.kav) | misuse | negative | its Float given to an Int |
| n/a | fails | | gives a float for every float: out of its domain it is inf or NaN, never a panic (5.9) |
| [recipes-hours-and-minutes](recipes-hours-and-minutes.kav) | recipes | positive | hours split into hours and minutes |
| [recipes-degrees-minutes-seconds](recipes-degrees-minutes-seconds.kav) | recipes | positive | a latitude in degrees, minutes and seconds |
| [recipes-speed-display](recipes-speed-display.kav) | recipes | positive | whole units shown toward zero |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, 1 row | in a module constant and through parameters, the same value |
| [conformance: math-trunc-sign-and-copysign](../../../conformance/14-standard-library/math-trunc-sign-and-copysign.kav) | basic | conformance | already a conformance test, linked, not copied |
