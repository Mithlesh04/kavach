# int.sub

`x.sub(y)` is the method of the `Sub` interface that whole numbers meet as they are: the same as `x - y`, overflow panic included ([2.16](../../../../docs/spec/02-types/16-operators.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-stock-left](basic-stock-left.kav) | basic | positive | 20 - 8 as a method |
| [conformance: operators-in-generic-code](../../../conformance/02-types/operators-in-generic-code.kav) | basic | conformance | already a conformance test, linked, not copied |
| [forms-method-and-operator](forms-method-and-operator.kav) | forms | positive | `x.sub(y)` and `x - y` |
| n/a | layout | | made by the tool from the other cases |
| [inputs-expression](inputs-expression.kav) | inputs | positive | an expression as the argument |
| [types.cases.toml](types.cases.toml) | types | positive, 11 rows | each whole-number type |
| [nest-in-division](nest-in-division.kav) | nest | positive | inside a division |
| [chain-then-abs](chain-then-abs.kav) | chain | positive | then `abs` |
| [places-in-a-lambda](places-in-a-lambda.kav) | places | positive | inside `map`'s lambda |
| [mix-in-a-for-loop](mix-in-a-for-loop.kav) | mix | positive | neighbours of a list in a `for` loop |
| [mix-match-guard.cases.toml](../mix-match-guard.cases.toml) | mix | positive, 1 row | the row `sub`: worked out in a `match`, with a guard on the sign |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | differences that reach each type's ends |
| [misuse-no-argument](misuse-no-argument.kav) | misuse | negative | no argument |
| [fails.cases.toml](fails.cases.toml) | fails | failure, 4 rows | below zero, below the smallest |
| [recipes-stock-after-orders](recipes-stock-after-orders.kav) | recipes | positive | stock left after orders |
| [recipes-hours-worked](recipes-hours-worked.kav) | recipes | positive | hours worked from start and end times |
| [recipes-stock-count](recipes-stock-count.kav) | recipes | positive | a stock count against the books |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, 1 row | the row `sub`: a constant and a parameter that fit give one result; whether a known overflow through `sub` itself is refused, as through its operator, is open (1.8) |
| [stages-known.cases.toml](../stages-known.cases.toml) | stages | negative, 9 rows | a known overflow or zero divisor, written with the operator, is a compile error (1.8); its running pair is a panic in the limits and ops tables |
