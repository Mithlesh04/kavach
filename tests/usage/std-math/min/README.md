# std.math.min

`math.min(a, b)` is the method `a.min(b)` (14.2) written as a function: the smaller of two numbers of one type, `NaN` when either is `NaN`. `math.min(2.5, 1.0)` is `1.0` ([14.5](../../../../docs/spec/14-standard-library/05-math.md)). The method is in [int/min](../../int/min/README.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-cheaper-price](basic-cheaper-price.kav) | basic | positive | the cheaper of two prices |
| [forms-function-and-method](forms-function-and-method.kav) | forms | positive | math.min and the method min |
| n/a | layout | | made by the tool from the other cases |
| [inputs-call-results](inputs-call-results.kav) | inputs | positive | two call results |
| [types.cases.toml](types.cases.toml) | types | positive, 4 rows | BigInt, UInt16, Int32, Decimal |
| [nest-in-min](nest-in-min.kav) | nest | positive | min inside min |
| [chain-abs](chain-abs.kav) | chain | positive | min, then abs |
| [places-in-a-lambda](places-in-a-lambda.kav) | places | positive | math.min inside a lambda |
| [mix-optional](mix-optional.kav) | mix | positive | math.min with an optional |
| [mix-match-guard.cases.toml](../mix-match-guard.cases.toml) | mix | positive, 1 row | the row `min`: matched by arms with guards on the result |
| [mix-while-break.cases.toml](../mix-while-break.cases.toml) | mix | positive, 1 row | the row `min`: in a `while` loop that ends with `break` |
| [mix-optional-field.cases.toml](../mix-optional-field.cases.toml) | mix | positive, 1 row | the row `min`: on a record's `Float?` field, with `if let` and `??` |
| [mix-lambda-closure.cases.toml](../mix-lambda-closure.cases.toml) | mix | positive, 1 row | the row `min`: in a lambda that keeps a copy of a local, given to `map` |
| [mix-record-method.cases.toml](../mix-record-method.cases.toml) | mix | positive, 1 row | the row `min`: in a record's method, over a frozen list of records |
| [mix-named-defaults.cases.toml](../mix-named-defaults.cases.toml) | mix | positive, 1 row | the row `min`: in a function with defaults, called with named arguments |
| [mix-dict-of-tuples.cases.toml](../mix-dict-of-tuples.cases.toml) | mix | positive, 1 row | the row `min`: stored as a tuple in a dict, printed whole |
| [mix-union-payload.cases.toml](../mix-union-payload.cases.toml) | mix | positive, 1 row | the row `min`: on a union variant's field, in a `match` arm |
| [mix-spawn-wait.cases.toml](../mix-spawn-wait.cases.toml) | mix | positive, 1 row | the row `min`: in two spawned tasks, waited for in order |
| [mix-module-constant-example.cases.toml](../mix-module-constant-example.cases.toml) | mix | positive, 1 row | the row `min`: in a function with an `example` that reads a module constant |
| [mix-for-continue-block.cases.toml](../mix-for-continue-block.cases.toml) | mix | positive, 1 row | the row `min`: in a `for` loop with `continue`, inside a block whose last value is kept |
| [mix-int-match-guard.cases.toml](../mix-int-match-guard.cases.toml) | mix | positive, 1 row | the row `min`: matched by literal arms and an arm with a guard |
| [mix-int-fail-catch.cases.toml](../mix-int-fail-catch.cases.toml) | mix | positive, 1 row | the row `min`: in a `! Error` function that fails before a contract would break, caught with a fallback |
| [mix-int-spawn-wait.cases.toml](../mix-int-spawn-wait.cases.toml) | mix | positive, 1 row | the row `min`: in two spawned tasks, waited for in order |
| [mix-int-module-constant-example.cases.toml](../mix-int-module-constant-example.cases.toml) | mix | positive, 1 row | the row `min`: in a function with `require` and an `example` that reads a module constant |
| [mix-int-lambda-closure.cases.toml](../mix-int-lambda-closure.cases.toml) | mix | positive, 1 row | the row `min`: in a lambda that keeps a copy of a local, given to `map` |
| [mix-int-while-break.cases.toml](../mix-int-while-break.cases.toml) | mix | positive, 1 row | the row `min`: the test of an `if` in a `while` loop that ends with `break` |
| [mix-int-record-dict.cases.toml](../mix-int-record-dict.cases.toml) | mix | positive, 1 row | the row `min`: in a record's method, its results stored in a dict |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 7 rows | type ends, equal, infinity, NaN, Float32, Decimal |
| [misuse-mixed-types](misuse-mixed-types.kav) | misuse | negative | an Int and a Float |
| n/a | fails | | it gives one of its two numbers, or NaN: it never fails |
| [recipes-capped-discount](recipes-capped-discount.kav) | recipes | positive | a discount capped at 1500 cents |
| [recipes-earliest-delivery](recipes-earliest-delivery.kav) | recipes | positive | the fastest delivery offer |
| [recipes-cash-machine](recipes-cash-machine.kav) | recipes | positive | a cash machine's payout |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, 1 row | in a module constant and through parameters, the same value |
| [conformance: math-abs-min-max-clamp-are-the-methods](../../../conformance/14-standard-library/math-abs-min-max-clamp-are-the-methods.kav) | basic | conformance | already a conformance test, linked, not copied |
| [conformance: math-min-takes-numbers](../../../conformance/14-standard-library/math-min-takes-numbers.kav) | misuse | conformance | already a conformance test, linked, not copied |
