# float.is_infinite

`x.is_infinite()` says whether a `Float` or `Float32` is `inf` or `-inf` ([14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md)). Whole numbers have no infinity; "no limit" for them is an optional that is `none` (1.7).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-no-lower-limit](basic-no-lower-limit.kav) | basic | positive | `-infinity` is infinite |
| n/a | forms | | one form: the method call |
| n/a | layout | | made by the tool from the other cases |
| [inputs-call-result](inputs-call-result.kav) | inputs | positive | a product past the largest `Float` |
| [types-float32](types-float32.kav) | types | positive | on a `Float32` |
| [nest-in-filter](nest-in-filter.kav) | nest | positive | inside a lambda that filters |
| n/a | chain | | it gives a `Bool`, which `if`, `not` and lambdas use rather than chain; see nest |
| [places-module-constant](places-module-constant.kav) | places | positive | in a module constant |
| [mix-optional](mix-optional.kav) | mix | positive | an infinite limit becomes none, the whole-number form of no limit |
| [mix-record-method.cases.toml](../mix-record-method.cases.toml) | mix | positive, 1 row | the row `is-infinite`: inside a record's method |
| [mix-dict-of-tuples.cases.toml](../mix-dict-of-tuples.cases.toml) | mix | positive, 1 row | the row `is-infinite`: in tuples kept in a dict, printed whole |
| [mix-lambda-closure.cases.toml](../mix-lambda-closure.cases.toml) | mix | positive, 1 row | the row `is-infinite`: in a lambda that closes over a local |
| [mix-spawn-wait.cases.toml](../mix-spawn-wait.cases.toml) | mix | positive, 1 row | the row `is-infinite`: in two spawned tasks, waited for in order |
| [mix-if-let.cases.toml](../mix-if-let.cases.toml) | mix | positive, 1 row | the row `is-infinite`: under an `if let` with an `else` |
| [mix-optional-chain.cases.toml](../mix-optional-chain.cases.toml) | mix | positive, 1 row | the row `is-infinite`: called through `?.`, with `??` for none |
| [mix-union-payload.cases.toml](../mix-union-payload.cases.toml) | mix | positive, 1 row | the row `is-infinite`: on a union variant's payload in a `match` |
| [mix-named-default.cases.toml](../mix-named-default.cases.toml) | mix | positive, 1 row | the row `is-infinite`: with default and named arguments |
| [mix-module-constant-example.cases.toml](../mix-module-constant-example.cases.toml) | mix | positive, 1 row | the row `is-infinite`: a module constant in an `example` |
| [mix-frozen-list.cases.toml](../mix-frozen-list.cases.toml) | mix | positive, 1 row | the row `is-infinite`: mapped over a frozen list |
| [mix-match-flag.cases.toml](../mix-match-flag.cases.toml) | mix | positive, 1 row | the row `is-infinite`: the guard of a `match` arm |
| [mix-for-continue.cases.toml](../mix-for-continue.cases.toml) | mix | positive, 1 row | the row `is-infinite`: in a `for` loop that goes on with `continue` |
| [mix-error-catch-continue.cases.toml](../mix-error-catch-continue.cases.toml) | mix | positive, 1 row | the row `is-infinite`: the reason a function fails, with `catch` and `continue` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 7 rows | the largest and lowest values, `NaN`, `-0.0`, a division by zero |
| [misuse-on-int](misuse-on-int.kav) | misuse | negative | an `Int` has no infinity |
| n/a | fails | | is_infinite never panics |
| [recipes-nearest-store](recipes-nearest-store.kav) | recipes | positive | the nearest store is found from infinity down; still infinite means there was none |
| [recipes-speed-limits](recipes-speed-limits.kav) | recipes | positive | speed limits where none is infinity |
| [recipes-route-time](recipes-route-time.kav) | recipes | positive | a route that never arrives |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, 1 row (`is-infinite`) | the same result for a constant and for a parameter |
| [conformance: float-is-nan-finite-and-infinite](../../../conformance/14-standard-library/float-is-nan-finite-and-infinite.kav) | edges | conformance | already a conformance test, linked, not copied |
| [conformance: infinity-is-a-float](../../../conformance/01-basics/infinity-is-a-float.kav) | edges | conformance | already a conformance test, linked, not copied |
