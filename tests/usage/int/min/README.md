# int.min

`x.min(y)` gives the smaller of two whole numbers of one type ([14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md)). Floats have their own `min`, with the `NaN` rule, in [float/min](../../float/min/README.md); `math.min(a, b)` is in [std-math/min](../../std-math/min/README.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-lower-fee](basic-lower-fee.kav) | basic | positive | the smaller of 30 and 25 |
| [conformance: number-methods](../../../conformance/14-standard-library/number-methods.kav) | basic | conformance | already a conformance test, linked, not copied |
| [conformance: float-min-max-and-clamp](../../../conformance/14-standard-library/float-min-max-and-clamp.kav) | basic | conformance | already a conformance test, linked, not copied |
| [forms-method-and-function](forms-method-and-function.kav) | forms | positive | `x.min(y)` and `math.min(x, y)` |
| n/a | layout | | made by the tool from the other cases |
| [inputs-expression](inputs-expression.kav) | inputs | positive | an expression as the argument |
| [types.cases.toml](types.cases.toml) | types | positive, 11 rows | each whole-number type |
| [nest-in-product](nest-in-product.kav) | nest | positive | min inside a product |
| [chain-then-max](chain-then-max.kav) | chain | positive | min, then max |
| [places-in-a-lambda](places-in-a-lambda.kav) | places | positive | inside `map`'s lambda |
| [mix-in-a-for-loop](mix-in-a-for-loop.kav) | mix | positive | the lowest reading in a `for` loop |
| [mix-match-guard.cases.toml](../mix-match-guard.cases.toml) | mix | positive, 1 row | the row `min`: worked out in a `match`, with a guard on the sign |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 7 rows | each type's ends, equal values, a range |
| [misuse-mixed-types](misuse-mixed-types.kav) | misuse | negative | an `Int8` and an `Int` |
| n/a | fails | | min never fails |
| [recipes-capped-discount](recipes-capped-discount.kav) | recipes | positive | a discount with a cap |
| [recipes-cheapest-carrier](recipes-cheapest-carrier.kav) | recipes | positive | the cheapest quote per region |
| [recipes-bikes-to-build](recipes-bikes-to-build.kav) | recipes | positive | bikes the parts allow, and what is left |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, 1 row | the row `min`: knowing the value while compiling changes nothing |
