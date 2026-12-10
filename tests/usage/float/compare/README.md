# float.compare

`x.compare(y)` is the method of `Comparable` that floats meet as they are: below 0 when `x` comes first, 0 when neither does, above 0 when `y` does. It gives 0 when neither comes first, as with a `NaN` ([2.16](../../../../docs/spec/02-types/16-operators.md)). The spec doesn't give the exact numbers below and above 0 for floats, so the cases check only their sign.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-higher-price](basic-higher-price.kav) | basic | positive | the higher price compares above 0 |
| n/a | forms | | one form: the method call |
| n/a | layout | | made by the tool from the other cases |
| [inputs-call-argument](inputs-call-argument.kav) | inputs | positive | a call's result as the argument |
| [types-generic](types-generic.kav) | types | positive | through a `T: Comparable` bound |
| [nest-in-if](nest-in-if.kav) | nest | positive | compare as an `if` test |
| [chain-then-is-even](chain-then-is-even.kav) | chain | positive | the `Int` it gives feeds `is_even` |
| [places-lambda](places-lambda.kav) | places | positive | inside a lambda |
| [mix-if-else](mix-if-else.kav) | mix | positive | the sign of compare picks one of three branches of an if |
| [mix-record-method.cases.toml](../mix-record-method.cases.toml) | mix | positive, 1 row | the row `compare`: inside a record's method |
| [mix-dict-of-tuples.cases.toml](../mix-dict-of-tuples.cases.toml) | mix | positive, 1 row | the row `compare`: in tuples kept in a dict, printed whole |
| [mix-lambda-closure.cases.toml](../mix-lambda-closure.cases.toml) | mix | positive, 1 row | the row `compare`: in a lambda that closes over a local |
| [mix-spawn-wait.cases.toml](../mix-spawn-wait.cases.toml) | mix | positive, 1 row | the row `compare`: in two spawned tasks, waited for in order |
| [mix-if-let.cases.toml](../mix-if-let.cases.toml) | mix | positive, 1 row | the row `compare`: under an `if let` with an `else` |
| [mix-union-payload.cases.toml](../mix-union-payload.cases.toml) | mix | positive, 1 row | the row `compare`: on a union variant's payload in a `match` |
| [mix-named-default.cases.toml](../mix-named-default.cases.toml) | mix | positive, 1 row | the row `compare`: with default and named arguments |
| [mix-module-constant-example.cases.toml](../mix-module-constant-example.cases.toml) | mix | positive, 1 row | the row `compare`: a module constant in an `example` |
| [mix-frozen-list.cases.toml](../mix-frozen-list.cases.toml) | mix | positive, 1 row | the row `compare`: mapped over a frozen list |
| [mix-match-flag.cases.toml](../mix-match-flag.cases.toml) | mix | positive, 1 row | the row `compare`: the guard of a `match` arm |
| [mix-for-continue.cases.toml](../mix-for-continue.cases.toml) | mix | positive, 1 row | the row `compare`: in a `for` loop that goes on with `continue` |
| [mix-error-catch-continue.cases.toml](../mix-error-catch-continue.cases.toml) | mix | positive, 1 row | the row `compare`: the reason a function fails, with `catch` and `continue` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 7 rows | both zeros, infinities, `NaN`, the smallest values |
| [misuse-int-argument](misuse-int-argument.kav) | misuse | negative | an `Int` argument |
| n/a | fails | | compare never panics |
| [recipes-sort-products](recipes-sort-products.kav) | recipes | positive | a product type is Comparable by its price, using the Float's compare, so a list of them sorts |
| [recipes-race-results](recipes-race-results.kav) | recipes | positive | race results sorted by time, then name |
| [recipes-merge-sorted-readings](recipes-merge-sorted-readings.kav) | recipes | positive | two sorted lists merged |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, 1 row (`compare`) | the same result for a constant and for a parameter |
| [conformance: float-compare-of-nan-is-zero](../../../conformance/02-types/float-compare-of-nan-is-zero.kav) | edges | conformance | already a conformance test, linked, not copied |
