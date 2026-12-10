# float.min

`x.min(y)` gives the smaller of two floats of one type, and `NaN` when either is `NaN`, as IEEE 754 says ([14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md)). Whole numbers have their own `min` in [int/min](../../int/min/README.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-cooler-reading](basic-cooler-reading.kav) | basic | positive | the smaller of two readings |
| [forms-function](forms-function.kav) | forms | positive | method and `math` function forms |
| n/a | layout | | made by the tool from the other cases |
| [inputs-expression-argument](inputs-expression-argument.kav) | inputs | positive | an expression as the argument |
| [types-float32](types-float32.kav) | types | positive | on a `Float32` |
| [nest-in-division](nest-in-division.kav) | nest | positive | min inside a division |
| [chain-then-max](chain-then-max.kav) | chain | positive | min, then max |
| [places-module-constant](places-module-constant.kav) | places | positive | in a module constant |
| [mix-for-loop](mix-for-loop.kav) | mix | positive | a for loop keeps the lowest reading, starting from infinity |
| [mix-record-method.cases.toml](../mix-record-method.cases.toml) | mix | positive, 1 row | the row `min`: inside a record's method |
| [mix-dict-of-tuples.cases.toml](../mix-dict-of-tuples.cases.toml) | mix | positive, 1 row | the row `min`: in tuples kept in a dict, printed whole |
| [mix-lambda-closure.cases.toml](../mix-lambda-closure.cases.toml) | mix | positive, 1 row | the row `min`: in a lambda that closes over a local |
| [mix-spawn-wait.cases.toml](../mix-spawn-wait.cases.toml) | mix | positive, 1 row | the row `min`: in two spawned tasks, waited for in order |
| [mix-if-let.cases.toml](../mix-if-let.cases.toml) | mix | positive, 1 row | the row `min`: under an `if let` with an `else` |
| [mix-optional-chain.cases.toml](../mix-optional-chain.cases.toml) | mix | positive, 1 row | the row `min`: called through `?.`, with `??` for none |
| [mix-union-payload.cases.toml](../mix-union-payload.cases.toml) | mix | positive, 1 row | the row `min`: on a union variant's payload in a `match` |
| [mix-named-default.cases.toml](../mix-named-default.cases.toml) | mix | positive, 1 row | the row `min`: with default and named arguments |
| [mix-module-constant-example.cases.toml](../mix-module-constant-example.cases.toml) | mix | positive, 1 row | the row `min`: a module constant in an `example` |
| [mix-frozen-list.cases.toml](../mix-frozen-list.cases.toml) | mix | positive, 1 row | the row `min`: mapped over a frozen list |
| [mix-match-guard.cases.toml](../mix-match-guard.cases.toml) | mix | positive, 1 row | the row `min`: matched by arms with guards |
| [mix-while-break.cases.toml](../mix-while-break.cases.toml) | mix | positive, 1 row | the row `min`: the test of a `break` in a `while` loop |
| [mix-error-try.cases.toml](../mix-error-try.cases.toml) | mix | positive, 1 row | the row `min`: in a function that fails, called with `try`, caught in `main` |
| [mix-block-if.cases.toml](../mix-block-if.cases.toml) | mix | positive, 1 row | the row `min`: in a block's last value, then an `if` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 6 rows | infinities, the smallest values, equal values |
| [misuse-int-argument](misuse-int-argument.kav) | misuse | negative | an `Int` argument for a `Float` |
| n/a | fails | | min never panics |
| [recipes-capped-shipping](recipes-capped-shipping.kav) | recipes | positive | shipping costs 2.0 a kilo, capped at 10.0 |
| [recipes-cheapest-flight](recipes-cheapest-flight.kav) | recipes | positive | the cheapest fare per city |
| [recipes-top-speed](recipes-top-speed.kav) | recipes | positive | a speed held at its top |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, 1 row (`min`) | the same result for a constant and for a parameter |
| [conformance: float-min-max-and-clamp](../../../conformance/14-standard-library/float-min-max-and-clamp.kav) | basic | conformance | already a conformance test, linked, not copied |
| [conformance: min-max-and-clamp-give-nan-for-nan](../../../conformance/14-standard-library/min-max-and-clamp-give-nan-for-nan.kav) | edges | conformance | already a conformance test, linked, not copied |
