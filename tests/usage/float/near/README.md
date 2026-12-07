# float.near

`x.near(y)` says whether two floats are equal but for rounding: the same, within one billionth of the larger, or within `1e-12` of each other near zero; for `Float32`, within one hundred-thousandth, or `1e-6` near zero. `NaN` is near nothing, and an infinity only itself ([14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md), [14.7](../../../../docs/spec/14-standard-library/07-test.md)). Other tolerances are `test.is_close`.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-three-tenths](basic-three-tenths.kav) | basic | positive | 0.1 × 3 is near 0.3 |
| n/a | forms | | one form: the method call |
| n/a | layout | | made by the tool from the other cases |
| [inputs-call-argument](inputs-call-argument.kav) | inputs | positive | a call's result as the argument |
| [types-float32](types-float32.kav) | types | positive | on a `Float32` |
| [nest-in-if](nest-in-if.kav) | nest | positive | a sum of ten tenths tested in an `if` |
| n/a | chain | | it gives a `Bool`, which `if`, `not` and lambdas use rather than chain; see nest |
| [places-lambda](places-lambda.kav) | places | positive | inside a lambda |
| [mix-match-guard](mix-match-guard.kav) | mix | positive | near is the guard of a match arm |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 8 rows | each side of each tolerance, both zeros |
| [misuse-tolerance-argument](misuse-tolerance-argument.kav) | misuse | negative | no tolerance argument |
| n/a | fails | | near never panics |
| [recipes-bill-split](recipes-bill-split.kav) | recipes | positive | a bill split three ways adds back up to the bill, but for rounding |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, 1 row (`near`) | the same result for a constant and for a parameter |
| [conformance: float-near](../../../conformance/14-standard-library/float-near.kav) | basic | conformance | already a conformance test, linked, not copied |
| [conformance: near-allows-for-the-type](../../../conformance/14-standard-library/near-allows-for-the-type.kav) | basic | conformance | already a conformance test, linked, not copied |
| [conformance: float-near-infinity-is-near-only-itself](../../../conformance/14-standard-library/float-near-infinity-is-near-only-itself.kav) | edges | conformance | already a conformance test, linked, not copied |
| [conformance: float-near-nan-is-near-nothing](../../../conformance/14-standard-library/float-near-nan-is-near-nothing.kav) | edges | conformance | already a conformance test, linked, not copied |
| [conformance: number-near-is-only-for-floats](../../../conformance/14-standard-library/number-near-is-only-for-floats.kav) | misuse | conformance | already a conformance test, linked, not copied |
