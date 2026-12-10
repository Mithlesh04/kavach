# float.abs

`x.abs()` gives the absolute value of a `Float` or `Float32`, in its own type. It never panics: `-inf` gives `inf`, and `-0.0` gives `0.0` ([14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md)). Whole numbers have their own `abs` in [int/abs](../../int/abs/README.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-negative-drift](basic-negative-drift.kav) | basic | positive | abs of -0.125 is 0.125 |
| [forms-function](forms-function.kav) | forms | positive | method and `math` function forms |
| n/a | layout | | made by the tool from the other cases |
| [inputs-call-result](inputs-call-result.kav) | inputs | positive | abs of a call's result |
| [types-float32](types-float32.kav) | types | positive | on a `Float32` |
| [nest-in-arithmetic](nest-in-arithmetic.kav) | nest | positive | abs of a difference inside a product |
| [chain-then-min](chain-then-min.kav) | chain | positive | abs, then min |
| [places-lambda](places-lambda.kav) | places | positive | inside a lambda |
| [mix-for-loop](mix-for-loop.kav) | mix | positive | a for loop adds up how far each move went, whatever its direction |
| [mix-record-method.cases.toml](../mix-record-method.cases.toml) | mix | positive, 1 row | the row `abs`: inside a record's method |
| [mix-dict-of-tuples.cases.toml](../mix-dict-of-tuples.cases.toml) | mix | positive, 1 row | the row `abs`: in tuples kept in a dict, printed whole |
| [mix-lambda-closure.cases.toml](../mix-lambda-closure.cases.toml) | mix | positive, 1 row | the row `abs`: in a lambda that closes over a local |
| [mix-spawn-wait.cases.toml](../mix-spawn-wait.cases.toml) | mix | positive, 1 row | the row `abs`: in two spawned tasks, waited for in order |
| [mix-if-let.cases.toml](../mix-if-let.cases.toml) | mix | positive, 1 row | the row `abs`: under an `if let` with an `else` |
| [mix-optional-chain.cases.toml](../mix-optional-chain.cases.toml) | mix | positive, 1 row | the row `abs`: called through `?.`, with `??` for none |
| [mix-union-payload.cases.toml](../mix-union-payload.cases.toml) | mix | positive, 1 row | the row `abs`: on a union variant's payload in a `match` |
| [mix-named-default.cases.toml](../mix-named-default.cases.toml) | mix | positive, 1 row | the row `abs`: with default and named arguments |
| [mix-module-constant-example.cases.toml](../mix-module-constant-example.cases.toml) | mix | positive, 1 row | the row `abs`: a module constant in an `example` |
| [mix-frozen-list.cases.toml](../mix-frozen-list.cases.toml) | mix | positive, 1 row | the row `abs`: mapped over a frozen list |
| [mix-match-guard.cases.toml](../mix-match-guard.cases.toml) | mix | positive, 1 row | the row `abs`: matched by arms with guards |
| [mix-while-break.cases.toml](../mix-while-break.cases.toml) | mix | positive, 1 row | the row `abs`: the test of a `break` in a `while` loop |
| [mix-error-try.cases.toml](../mix-error-try.cases.toml) | mix | positive, 1 row | the row `abs`: in a function that fails, called with `try`, caught in `main` |
| [mix-block-if.cases.toml](../mix-block-if.cases.toml) | mix | positive, 1 row | the row `abs`: in a block's last value, then an `if` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 7 rows | negative zero, minus infinity, the lowest and smallest values |
| [misuse-whole-number-result](misuse-whole-number-result.kav) | misuse | negative | abs keeps the float type |
| n/a | fails | | a float's abs never panics |
| [recipes-within-tolerance](recipes-within-tolerance.kav) | recipes | positive | a machined part passes when it is within a tolerance of its target size |
| [recipes-sensor-drift](recipes-sensor-drift.kav) | recipes | positive | a thermometer's drift either way |
| [recipes-forecast-error](recipes-forecast-error.kav) | recipes | positive | a forecast's mean absolute error |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, 2 rows (`abs`, `abs-Float32`) | the same result for a constant and for a parameter |
| [conformance: number-methods](../../../conformance/14-standard-library/number-methods.kav) | basic | conformance | already a conformance test, linked, not copied |
| [conformance: number-abs-on-every-number-type](../../../conformance/14-standard-library/number-abs-on-every-number-type.kav) | basic | conformance | already a conformance test, linked, not copied |
