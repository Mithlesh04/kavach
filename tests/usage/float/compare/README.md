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
| [edges.cases.toml](edges.cases.toml) | edges | positive, 7 rows | both zeros, infinities, `NaN`, the smallest values |
| [misuse-int-argument](misuse-int-argument.kav) | misuse | negative | an `Int` argument |
| n/a | fails | | compare never panics |
| [recipes-sort-products](recipes-sort-products.kav) | recipes | positive | a product type is Comparable by its price, using the Float's compare, so a list of them sorts |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, 1 row (`compare`) | the same result for a constant and for a parameter |
| [conformance: float-compare-of-nan-is-zero](../../../conformance/02-types/float-compare-of-nan-is-zero.kav) | edges | conformance | already a conformance test, linked, not copied |
