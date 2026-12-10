# int.mul

`x.mul(y)` is the method of the `Mul` interface that whole numbers meet as they are: the same as `x * y`, overflow panic included ([2.16](../../../../docs/spec/02-types/16-operators.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-price-times-count](basic-price-times-count.kav) | basic | positive | 12 * 3 as a method |
| [conformance: operators-in-generic-code](../../../conformance/02-types/operators-in-generic-code.kav) | basic | conformance | already a conformance test, linked, not copied |
| [forms-method-and-operator](forms-method-and-operator.kav) | forms | positive | `x.mul(y)` and `x * y` |
| n/a | layout | | made by the tool from the other cases |
| [inputs-call-result](inputs-call-result.kav) | inputs | positive | a call's result as the argument |
| [types.cases.toml](types.cases.toml) | types | positive, 11 rows | each whole-number type |
| [nest-in-sum](nest-in-sum.kav) | nest | positive | inside a sum |
| [chain-then-add](chain-then-add.kav) | chain | positive | then `add` |
| [places-in-a-lambda](places-in-a-lambda.kav) | places | positive | inside `map`'s lambda |
| [mix-in-a-for-loop](mix-in-a-for-loop.kav) | mix | positive | pairs taken apart in a `for` loop |
| [mix-match-guard.cases.toml](../mix-match-guard.cases.toml) | mix | positive, 1 row | the row `mul`: worked out in a `match`, with a guard on the sign |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 6 rows | products that reach each type's ends, by 0 and 1 |
| [misuse-float-argument](misuse-float-argument.kav) | misuse | negative | a `Float` argument for an `Int` |
| [fails.cases.toml](fails.cases.toml) | fails | failure, 4 rows | products past each type's ends panic |
| [recipes-seconds-in-days](recipes-seconds-in-days.kav) | recipes | positive | the seconds in a week |
| [recipes-bill-in-cents](recipes-bill-in-cents.kav) | recipes | positive | a bill in cents with tax |
| [recipes-scale-a-recipe](recipes-scale-a-recipe.kav) | recipes | positive | a recipe scaled to more people |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, 1 row | the row `mul`: a constant and a parameter that fit give one result; whether a known overflow through `mul` itself is refused, as through its operator, is open (1.8) |
| [stages-known.cases.toml](../stages-known.cases.toml) | stages | negative, 9 rows | a known overflow or zero divisor, written with the operator, is a compile error (1.8); its running pair is a panic in the limits and ops tables |
