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
| [edges.cases.toml](edges.cases.toml) | edges | positive, 7 rows | the largest and lowest values, `NaN`, `-0.0`, a division by zero |
| [misuse-on-int](misuse-on-int.kav) | misuse | negative | an `Int` has no infinity |
| n/a | fails | | is_infinite never panics |
| [recipes-nearest-store](recipes-nearest-store.kav) | recipes | positive | the nearest store is found from infinity down; still infinite means there was none |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, 1 row (`is-infinite`) | the same result for a constant and for a parameter |
| [conformance: float-is-nan-finite-and-infinite](../../../conformance/14-standard-library/float-is-nan-finite-and-infinite.kav) | edges | conformance | already a conformance test, linked, not copied |
| [conformance: infinity-is-a-float](../../../conformance/01-basics/infinity-is-a-float.kav) | edges | conformance | already a conformance test, linked, not copied |
