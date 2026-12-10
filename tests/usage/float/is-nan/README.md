# float.is_nan

`x.is_nan()` says whether a `Float` or `Float32` is `NaN`, the one value `==` never holds for ([14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-empty-average](basic-empty-average.kav) | basic | positive | 0.0 / 0.0 is NaN |
| n/a | forms | | one form: the method call |
| n/a | layout | | made by the tool from the other cases |
| [inputs-call-result](inputs-call-result.kav) | inputs | positive | on a call's result |
| [types-float32](types-float32.kav) | types | positive | on a `Float32` |
| [nest-in-count](nest-in-count.kav) | nest | positive | inside a lambda that counts |
| n/a | chain | | it gives a `Bool`, which `if`, `not` and lambdas use rather than chain; see nest |
| [places-match-guard](places-match-guard.kav) | places | positive | in a `match` guard |
| [mix-optional](mix-optional.kav) | mix | positive | a NaN reading becomes none, so the type says a value may be missing |
| [mix-record-method.cases.toml](../mix-record-method.cases.toml) | mix | positive, 1 row | the row `is-nan`: inside a record's method |
| [mix-dict-of-tuples.cases.toml](../mix-dict-of-tuples.cases.toml) | mix | positive, 1 row | the row `is-nan`: in tuples kept in a dict, printed whole |
| [mix-lambda-closure.cases.toml](../mix-lambda-closure.cases.toml) | mix | positive, 1 row | the row `is-nan`: in a lambda that closes over a local |
| [mix-spawn-wait.cases.toml](../mix-spawn-wait.cases.toml) | mix | positive, 1 row | the row `is-nan`: in two spawned tasks, waited for in order |
| [mix-if-let.cases.toml](../mix-if-let.cases.toml) | mix | positive, 1 row | the row `is-nan`: under an `if let` with an `else` |
| [mix-optional-chain.cases.toml](../mix-optional-chain.cases.toml) | mix | positive, 1 row | the row `is-nan`: called through `?.`, with `??` for none |
| [mix-union-payload.cases.toml](../mix-union-payload.cases.toml) | mix | positive, 1 row | the row `is-nan`: on a union variant's payload in a `match` |
| [mix-named-default.cases.toml](../mix-named-default.cases.toml) | mix | positive, 1 row | the row `is-nan`: with default and named arguments |
| [mix-module-constant-example.cases.toml](../mix-module-constant-example.cases.toml) | mix | positive, 1 row | the row `is-nan`: a module constant in an `example` |
| [mix-frozen-list.cases.toml](../mix-frozen-list.cases.toml) | mix | positive, 1 row | the row `is-nan`: mapped over a frozen list |
| [mix-match-flag.cases.toml](../mix-match-flag.cases.toml) | mix | positive, 1 row | the row `is-nan`: the guard of a `match` arm |
| [mix-for-continue.cases.toml](../mix-for-continue.cases.toml) | mix | positive, 1 row | the row `is-nan`: in a `for` loop that goes on with `continue` |
| [mix-error-catch-continue.cases.toml](../mix-error-catch-continue.cases.toml) | mix | positive, 1 row | the row `is-nan`: the reason a function fails, with `catch` and `continue` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 7 rows | zeros, infinities, the largest and smallest values |
| [misuse-on-int](misuse-on-int.kav) | misuse | negative | an `Int` has no `is_nan` |
| n/a | fails | | is_nan never panics |
| [recipes-average-without-gaps](recipes-average-without-gaps.kav) | recipes | positive | the average of sensor readings leaves out the missing ones, which are NaN |
| [recipes-missing-temperatures](recipes-missing-temperatures.kav) | recipes | positive | missing temperatures left out of an average |
| [recipes-peak-skipping-gaps](recipes-peak-skipping-gaps.kav) | recipes | positive | a peak that skips NaN |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, 1 row (`is-nan`) | the same result for a constant and for a parameter |
| [conformance: float-is-nan-finite-and-infinite](../../../conformance/14-standard-library/float-is-nan-finite-and-infinite.kav) | edges | conformance | already a conformance test, linked, not copied |
| [conformance: nan-is-not-equal-to-itself](../../../conformance/02-types/nan-is-not-equal-to-itself.kav) | edges | conformance | already a conformance test, linked, not copied |
