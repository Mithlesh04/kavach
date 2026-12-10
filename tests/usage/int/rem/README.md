# int.rem

`x.rem(y)` is the method of the `Rem` interface that whole numbers meet as they are: the same as `x % y`, which keeps the sign of `x`; a remainder by zero panics ([2.16](../../../../docs/spec/02-types/16-operators.md), [1.8](../../../../docs/spec/01-basics/08-operators.md)). For the remainder with the sign of `y`, use [mod](../mod/README.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-left-over](basic-left-over.kav) | basic | positive | 17 % 5 is 2 |
| [conformance: operators-in-generic-code](../../../conformance/02-types/operators-in-generic-code.kav) | basic | conformance | already a conformance test, linked, not copied |
| [forms-method-and-operator](forms-method-and-operator.kav) | forms | positive | `x.rem(y)` and `x % y` |
| n/a | layout | | made by the tool from the other cases |
| [inputs-call-result](inputs-call-result.kav) | inputs | positive | a call's result as the argument |
| [types.cases.toml](types.cases.toml) | types | positive, 10 rows | each whole-number type |
| [nest-in-comparison](nest-in-comparison.kav) | nest | positive | compared with 0 |
| [chain-then-abs](chain-then-abs.kav) | chain | positive | then `abs` |
| [places-in-a-lambda](places-in-a-lambda.kav) | places | positive | inside `filter`'s lambda |
| [mix-with-if](mix-with-if.kav) | mix | positive | an `if` on it in a `for` loop |
| [mix-match-guard.cases.toml](../mix-match-guard.cases.toml) | mix | positive, 1 row | the row `rem`: worked out in a `match`, with a guard on the sign |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | negative sides, the smallest by -1 |
| [misuse-too-many-arguments](misuse-too-many-arguments.kav) | misuse | negative | two arguments |
| [fails.cases.toml](fails.cases.toml) | fails | failure, 3 rows | by zero |
| [conformance: narrow-division-overflow-panics](../../../conformance/05-errors/narrow-division-overflow-panics.kav) | fails | conformance | already a conformance test, linked, not copied |
| [recipes-pack-boxes](recipes-pack-boxes.kav) | recipes | positive | boxes of 12 and the loose items |
| [recipes-isbn-10](recipes-isbn-10.kav) | recipes | positive | an ISBN-10 check character |
| [recipes-round-robin](recipes-round-robin.kav) | recipes | positive | tasks handed out in turn |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, 1 row | the row `rem`: a constant and a parameter give one result; whether a known zero divisor through `rem` itself is refused, as through its operator, is open (1.8) |
| [stages-known.cases.toml](../stages-known.cases.toml) | stages | negative, 9 rows | a known overflow or zero divisor, written with the operator, is a compile error (1.8); its running pair is a panic in the limits and ops tables |
