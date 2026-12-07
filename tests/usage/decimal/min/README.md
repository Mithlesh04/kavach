# decimal.min

`d.min(e)` gives the smaller of two plain `Decimal`s; `math.min(d, e)` is the same ([14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md), [14.5](../../../../docs/spec/14-standard-library/05-math.md)). A literal argument takes the `Decimal` type from its place. A `Decimal<digits: d, places: p>`'s methods are not built yet (2.1), so its case is marked `Known-bug`.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-cheaper-quote](basic-cheaper-quote.kav) | basic | positive | the cheaper of two quotes |
| [forms-math-function](forms-math-function.kav) | forms | positive | the method and `math.min` |
| n/a | layout | | made by the tool from the other cases |
| [inputs-call-argument](inputs-call-argument.kav) | inputs | positive | a call's result as the argument |
| [types-fixed-places](types-fixed-places.kav) | types | positive, known bug | on a `Decimal<digits: 6, places: 2>` |
| [nest-in-subtraction](nest-in-subtraction.kav) | nest | positive | a capped discount taken off a price |
| [chain-then-round](chain-then-round.kav) | chain | positive | min, then round |
| [places-in-lambda](places-in-lambda.kav) | places | positive | inside a lambda given to `map` |
| [mix-for-loop](mix-for-loop.kav) | mix | positive | the cheapest quote in a `for` loop over a slice |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | negatives, tiny and huge values, equal values |
| [misuse-float-argument](misuse-float-argument.kav) | misuse | negative | a `Float` argument |
| n/a | fails | | min never panics |
| [recipes-cap-a-refund](recipes-cap-a-refund.kav) | recipes | positive | a refund never more than what was paid |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, a row of the group table | the same result from a known constant and from a parameter |
| [conformance: math-abs-min-max-clamp-are-the-methods](../../../conformance/14-standard-library/math-abs-min-max-clamp-are-the-methods.kav) | forms | conformance | already a conformance test, linked, not copied |
