# decimal.clamp

`d.clamp(lo, hi)` gives a plain `Decimal` limited to `lo..=hi`; `math.clamp(d, lo, hi)` is the same. `lo` above `hi` breaks its contract: a panic ([14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md), [14.5](../../../../docs/spec/14-standard-library/05-math.md)). A `Decimal<digits: d, places: p>`'s methods are not built yet (2.1), so its case is marked `Known-bug`.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-discount-rate](basic-discount-rate.kav) | basic | positive | a rate kept from 0 to 0.30 |
| [forms-math-function](forms-math-function.kav) | forms | positive | the method and `math.clamp` |
| n/a | layout | | made by the tool from the other cases |
| [inputs-call-bounds](inputs-call-bounds.kav) | inputs | positive | bounds from function calls |
| [types-fixed-places](types-fixed-places.kav) | types | positive, known bug | on a `Decimal<digits: 4, places: 2>` |
| [nest-in-product](nest-in-product.kav) | nest | positive | inside a product |
| [chain-then-round](chain-then-round.kav) | chain | positive | clamp, then round |
| [places-in-lambda](places-in-lambda.kav) | places | positive | inside a lambda given to `map` |
| [mix-record-sum](mix-record-sum.kav) | mix | positive | a record's field clamped inside a list's `sum` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | a negative bound, equal bounds, a huge value |
| [misuse-int-bound](misuse-int-bound.kav) | misuse | negative | an `Int` bound |
| [fails-low-above-high](fails-low-above-high.kav) | fails | failure | `lo` above `hi` panics |
| [recipes-progress](recipes-progress.kav) | recipes | positive | progress kept from 0 to 1 |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, a row of the group table | the same result from a known constant and from a parameter |
| [stages-known-bounds](stages-known-bounds.kav) | stages | negative | known bounds, low above high, are refused while compiling |
| [conformance: number-clamp-keeps-both-ends](../../../conformance/14-standard-library/number-clamp-keeps-both-ends.kav) | basic | conformance | already a conformance test, linked, not copied |
| [conformance: math-abs-min-max-clamp-are-the-methods](../../../conformance/14-standard-library/math-abs-min-max-clamp-are-the-methods.kav) | forms | conformance | already a conformance test, linked, not copied |
