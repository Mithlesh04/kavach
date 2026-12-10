# float.is_finite

`x.is_finite()` says whether a `Float` or `Float32` is a number that is neither `NaN` nor an infinity ([14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-speed](basic-speed.kav) | basic | positive | an ordinary number is finite |
| n/a | forms | | one form: the method call |
| n/a | layout | | made by the tool from the other cases |
| [inputs-call-result](inputs-call-result.kav) | inputs | positive | on a call's result |
| [types-float32](types-float32.kav) | types | positive | on a `Float32` |
| [nest-in-if](nest-in-if.kav) | nest | positive | `not x.is_finite()` as an `if` test |
| n/a | chain | | it gives a `Bool`, which `if`, `not` and lambdas use rather than chain; see nest |
| [places-lambda](places-lambda.kav) | places | positive | inside a lambda |
| [mix-for-continue](mix-for-continue.kav) | mix | positive | a for loop skips values that aren't finite with continue |
| [mix-record-method.cases.toml](../mix-record-method.cases.toml) | mix | positive, 1 row | the row `is-finite`: inside a record's method |
| [mix-dict-of-tuples.cases.toml](../mix-dict-of-tuples.cases.toml) | mix | positive, 1 row | the row `is-finite`: in tuples kept in a dict, printed whole |
| [mix-lambda-closure.cases.toml](../mix-lambda-closure.cases.toml) | mix | positive, 1 row | the row `is-finite`: in a lambda that closes over a local |
| [mix-spawn-wait.cases.toml](../mix-spawn-wait.cases.toml) | mix | positive, 1 row | the row `is-finite`: in two spawned tasks, waited for in order |
| [mix-if-let.cases.toml](../mix-if-let.cases.toml) | mix | positive, 1 row | the row `is-finite`: under an `if let` with an `else` |
| [mix-optional-chain.cases.toml](../mix-optional-chain.cases.toml) | mix | positive, 1 row | the row `is-finite`: called through `?.`, with `??` for none |
| [mix-union-payload.cases.toml](../mix-union-payload.cases.toml) | mix | positive, 1 row | the row `is-finite`: on a union variant's payload in a `match` |
| [mix-named-default.cases.toml](../mix-named-default.cases.toml) | mix | positive, 1 row | the row `is-finite`: with default and named arguments |
| [mix-module-constant-example.cases.toml](../mix-module-constant-example.cases.toml) | mix | positive, 1 row | the row `is-finite`: a module constant in an `example` |
| [mix-frozen-list.cases.toml](../mix-frozen-list.cases.toml) | mix | positive, 1 row | the row `is-finite`: mapped over a frozen list |
| [mix-match-flag.cases.toml](../mix-match-flag.cases.toml) | mix | positive, 1 row | the row `is-finite`: the guard of a `match` arm |
| [mix-error-catch-continue.cases.toml](../mix-error-catch-continue.cases.toml) | mix | positive, 1 row | the row `is-finite`: the reason a function fails, with `catch` and `continue` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 7 rows | the largest and smallest values, `-0.0`, `NaN`, infinity |
| [misuse-argument](misuse-argument.kav) | misuse | negative | it takes no argument |
| n/a | fails | | is_finite never panics |
| [recipes-safe-share](recipes-safe-share.kav) | recipes | positive | a share is shown only when it is a finite number; dividing by zero shows n/a |
| [recipes-average-rate](recipes-average-rate.kav) | recipes | positive | an average of only the finite rates |
| [recipes-steps-before-overflow](recipes-steps-before-overflow.kav) | recipes | positive | steps until a product overflows |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, 1 row (`is-finite`) | the same result for a constant and for a parameter |
| [conformance: float-is-nan-finite-and-infinite](../../../conformance/14-standard-library/float-is-nan-finite-and-infinite.kav) | edges | conformance | already a conformance test, linked, not copied |
| [conformance: infinity-is-a-float](../../../conformance/01-basics/infinity-is-a-float.kav) | edges | conformance | already a conformance test, linked, not copied |
