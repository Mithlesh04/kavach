# decimal.round_even

`d.round_even(places)` rounds a plain `Decimal` to `places` digits after the point, a half to the even digit, the accountants' rule. A `Decimal` with fewer places is given back as it is; `places` below 0 panics ([14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-tie-to-even](basic-tie-to-even.kav) | basic | positive | 1.005 to 2 places is 1.00 |
| [forms-named-places](forms-named-places.kav) | forms | positive | `places` passed by name |
| n/a | layout | | made by the tool from the other cases |
| [inputs-call-result](inputs-call-result.kav) | inputs | positive | on a call's result |
| n/a | types | | takes and gives a plain `Decimal`; a `Decimal<digits: d, places: p>`'s methods are not built (2.1) |
| [nest-in-list](nest-in-list.kav) | nest | positive | inside a list literal |
| [chain-then-max](chain-then-max.kav) | chain | positive | round_even, then max |
| [places-in-lambda](places-in-lambda.kav) | places | positive | inside a lambda given to `map` |
| [mix-if](mix-if.kav) | mix | positive | an `if` picks round_even or round |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 7 rows | odd and even ties, near a half, fewer places |
| [misuse-no-places](misuse-no-places.kav) | misuse | negative | places left out |
| [recipes-interest](recipes-interest.kav) | recipes | positive | interest per account by the bankers' rule, then the total |
| [stages-known-negative-places](stages-known-negative-places.kav) | stages | negative | `places` of -1 written in the code always breaks the `require`: a compile error (7.7) |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, a row of the group table | the same result from a known constant and from a parameter |
| [conformance: floor-division-and-decimal-rounding](../../../conformance/14-standard-library/floor-division-and-decimal-rounding.kav) | basic | conformance | already a conformance test, linked, not copied |
| [conformance: decimal-round-even-on-negatives-and-ties](../../../conformance/14-standard-library/decimal-round-even-on-negatives-and-ties.kav) | edges | conformance | already a conformance test, linked, not copied |
| [conformance: decimal-round-even-to-negative-places-panics](../../../conformance/14-standard-library/decimal-round-even-to-negative-places-panics.kav) | fails | conformance | already a conformance test, linked, not copied |
