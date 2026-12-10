# int.compare

`x.compare(y)` is the method of the `Comparable` interface that whole numbers meet as they are: below 0 when `x` comes first, 0 when neither does, above 0 when `y` does; `7.compare(9)` is `-1` ([2.16](../../../../docs/spec/02-types/16-operators.md)). Generic code with `T: Comparable` uses it for `<` and the others. A float's `compare`, with its `NaN` rule, is in [float/compare](../../float/compare/README.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-price-and-budget](basic-price-and-budget.kav) | basic | positive | 80 comes before 100 |
| [forms-operator](forms-operator.kav) | forms | positive | compare below 0 and `<` agree |
| n/a | layout | | made by the tool; no line break changes a call's meaning |
| [inputs-call-results](inputs-call-results.kav) | inputs | positive | call results on both sides |
| [types-generic-bound](types-generic-bound.kav) | types | positive | on a `T: Comparable` given `UInt16`s and `Int8`s |
| [nest-in-if](nest-in-if.kav) | nest | positive | as an `if`'s test |
| [chain-to-a-sign](chain-to-a-sign.kav) | chain | positive | then `max` and `min`, to -1, 0 or 1 |
| [places-module-constant](places-module-constant.kav) | places | positive | in a module constant |
| [mix-for-loop](mix-for-loop.kav) | mix | positive | in a `for` loop with `if` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 6 rows | each type's ends, equal values |
| [misuse-float-argument](misuse-float-argument.kav) | misuse | negative | an `Int` compared with a `Float` |
| n/a | fails | | compare never fails |
| [recipes-version-order](recipes-version-order.kav) | recipes | positive | two versions ordered by major, then minor |
| [recipes-price-changes](recipes-price-changes.kav) | recipes | positive | prices marked up, down or the same |
| [recipes-binary-search](recipes-binary-search.kav) | recipes | positive | a binary search steered by compare |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, 1 row | the row `compare`: knowing the value while compiling changes nothing |
| [conformance: operators-in-generic-code](../../../conformance/02-types/operators-in-generic-code.kav) | basic | conformance | already a conformance test, linked, not copied |

The spec gives two exact results, `7.compare(9)` is `-1` and equal values give `0`; the other cases check the sign alone.
