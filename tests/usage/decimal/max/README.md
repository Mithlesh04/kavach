# decimal.max

`d.max(e)` gives the larger of two plain `Decimal`s; `math.max(d, e)` is the same ([14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md), [14.5](../../../../docs/spec/14-standard-library/05-math.md)). A literal argument takes the `Decimal` type from its place. A `Decimal<digits: d, places: p>`'s methods are not built yet (2.1), so its case is marked `Known-bug`.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-higher-bid](basic-higher-bid.kav) | basic | positive | the higher of two bids |
| [forms-math-function](forms-math-function.kav) | forms | positive | the method and `math.max` |
| n/a | layout | | made by the tool from the other cases |
| [inputs-expression-argument](inputs-expression-argument.kav) | inputs | positive | an expression as the receiver, a literal as the argument |
| [types-fixed-places](types-fixed-places.kav) | types | positive, known bug | on a `Decimal<digits: 6, places: 2>` |
| [nest-in-product](nest-in-product.kav) | nest | positive | inside a product |
| [chain-then-min](chain-then-min.kav) | chain | positive | max, then min |
| [places-in-lambda](places-in-lambda.kav) | places | positive | inside a lambda given to `map` |
| [mix-if](mix-if.kav) | mix | positive | an `if` tests what max picked |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | negatives, tiny and huge values, equal values |
| [misuse-mixed-places](misuse-mixed-places.kav) | misuse | negative | a `Decimal` with fixed places for a plain `Decimal` |
| n/a | fails | | max never panics |
| [recipes-minimum-charge](recipes-minimum-charge.kav) | recipes | positive | a delivery fee with a minimum charge |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, a row of the group table | the same result from a known constant and from a parameter |
| [conformance: math-abs-min-max-clamp-are-the-methods](../../../conformance/14-standard-library/math-abs-min-max-clamp-are-the-methods.kav) | forms | conformance | already a conformance test, linked, not copied |
