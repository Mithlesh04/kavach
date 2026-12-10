# int.div

`x.div(y)` is the method of the `Div` interface that whole numbers meet as they are: the same as `x / y`, cut toward zero; a division by zero panics ([2.16](../../../../docs/spec/02-types/16-operators.md), [1.8](../../../../docs/spec/01-basics/08-operators.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-whole-boxes](basic-whole-boxes.kav) | basic | positive | 17 / 5 is 3 |
| [conformance: operators-in-generic-code](../../../conformance/02-types/operators-in-generic-code.kav) | basic | conformance | already a conformance test, linked, not copied |
| [conformance: integer-division-truncates](../../../conformance/01-basics/integer-division-truncates.kav) | basic | conformance | already a conformance test, linked, not copied |
| [forms-method-and-operator](forms-method-and-operator.kav) | forms | positive | `x.div(y)` and `x / y` |
| n/a | layout | | made by the tool from the other cases |
| [inputs-parameters](inputs-parameters.kav) | inputs | positive | two parameters |
| [types.cases.toml](types.cases.toml) | types | positive, 11 rows | each whole-number type |
| [nest-in-product](nest-in-product.kav) | nest | positive | inside a product |
| [chain-then-abs](chain-then-abs.kav) | chain | positive | then `abs` |
| [places-in-a-lambda](places-in-a-lambda.kav) | places | positive | inside `map`'s lambda |
| [mix-with-match](mix-with-match.kav) | mix | positive | the quotient tested by a `match` |
| [mix-match-guard.cases.toml](../mix-match-guard.cases.toml) | mix | positive, 1 row | the row `div`: worked out in a `match`, with a guard on the sign |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 6 rows | negative sides, each type's smallest |
| [misuse-float-argument](misuse-float-argument.kav) | misuse | negative | a `Float` argument for an `Int` |
| [fails.cases.toml](fails.cases.toml) | fails | failure, 3 rows | by zero, the smallest by -1 |
| [recipes-split-a-bill](recipes-split-a-bill.kav) | recipes | positive | a bill split evenly, with what is left |
| [recipes-average-order](recipes-average-order.kav) | recipes | positive | each customer's average order |
| [recipes-track-lengths](recipes-track-lengths.kav) | recipes | positive | track lengths as minutes and seconds |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, 1 row | the row `div`: a constant and a parameter give one result; whether a known zero divisor through `div` itself is refused, as through its operator, is open (1.8) |
| [stages-known.cases.toml](../stages-known.cases.toml) | stages | negative, 9 rows | a known overflow or zero divisor, written with the operator, is a compile error (1.8); its running pair is a panic in the limits and ops tables |
