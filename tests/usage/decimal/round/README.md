# decimal.round

`d.round(places)` rounds a plain `Decimal` to `places` digits after the point, a half away from zero, as `math.round` does. A `Decimal` with fewer places is given back as it is; `places` below 0 panics ([14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-price-to-cents](basic-price-to-cents.kav) | basic | positive | 19.987 to 2 places |
| [forms-named-places](forms-named-places.kav) | forms | positive | `places` passed by name |
| n/a | layout | | made by the tool from the other cases |
| [inputs-places-expression](inputs-places-expression.kav) | inputs | positive | places given as an expression |
| n/a | types | | takes and gives a plain `Decimal`; a `Decimal<digits: d, places: p>`'s methods are not built (2.1), and a float has no `round` method |
| [nest-in-product](nest-in-product.kav) | nest | positive | a rounded price inside a product |
| [chain-then-abs](chain-then-abs.kav) | chain | positive | round, then abs |
| [places-in-lambda](places-in-lambda.kav) | places | positive | inside a lambda given to `map` |
| [mix-for-loop](mix-for-loop.kav) | mix | positive | each line's tax rounded in a `for` loop |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 7 rows | halves, a carry, zero places, fewer places, past 38 digits |
| [misuse-float-places](misuse-float-places.kav) | misuse | negative | places is an `Int` |
| [recipes-split-a-bill](recipes-split-a-bill.kav) | recipes | positive | a bill split three ways, to the cent |
| [stages-known-negative-places](stages-known-negative-places.kav) | stages | negative | `places` of -1 written in the code always breaks the `require`: a compile error (7.7) |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, a row of the group table | the same result from a known constant and from a parameter |
| [conformance: floor-division-and-decimal-rounding](../../../conformance/14-standard-library/floor-division-and-decimal-rounding.kav) | basic | conformance | already a conformance test, linked, not copied |
| [conformance: decimal-round-even-on-negatives-and-ties](../../../conformance/14-standard-library/decimal-round-even-on-negatives-and-ties.kav) | edges | conformance | already a conformance test, linked, not copied |
| [conformance: decimal-round-to-negative-places-panics](../../../conformance/14-standard-library/decimal-round-to-negative-places-panics.kav) | fails | conformance | already a conformance test, linked, not copied |
| [conformance: decimal-round-is-only-for-decimal](../../../conformance/14-standard-library/decimal-round-is-only-for-decimal.kav) | misuse | conformance | already a conformance test, linked, not copied |
