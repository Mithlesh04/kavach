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
| [edges.cases.toml](edges.cases.toml) | edges | positive, 7 rows | zeros, infinities, the largest and smallest values |
| [misuse-on-int](misuse-on-int.kav) | misuse | negative | an `Int` has no `is_nan` |
| n/a | fails | | is_nan never panics |
| [recipes-average-without-gaps](recipes-average-without-gaps.kav) | recipes | positive | the average of sensor readings leaves out the missing ones, which are NaN |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, 1 row (`is-nan`) | the same result for a constant and for a parameter |
| [conformance: float-is-nan-finite-and-infinite](../../../conformance/14-standard-library/float-is-nan-finite-and-infinite.kav) | edges | conformance | already a conformance test, linked, not copied |
| [conformance: nan-is-not-equal-to-itself](../../../conformance/02-types/nan-is-not-equal-to-itself.kav) | edges | conformance | already a conformance test, linked, not copied |
