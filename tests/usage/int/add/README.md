# int.add

`x.add(y)` is the method of the `Add` interface that whole numbers meet as they are: `7.add(2)` is `9`, the same as `7 + 2`, overflow panic included ([2.16](../../../../docs/spec/02-types/16-operators.md)). Generic code with `T: Add` uses it for `+`.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-two-counts](basic-two-counts.kav) | basic | positive | 7 + 5 as a method |
| [forms-operator](forms-operator.kav) | forms | positive | the method and `+` agree |
| n/a | layout | | made by the tool; no line break changes a call's meaning |
| [inputs-call-result](inputs-call-result.kav) | inputs | positive | a call's result as the argument |
| [types-generic-bound](types-generic-bound.kav) | types | positive | `+` on a `T: Add` given `UInt8`s |
| [nest-in-comparison](nest-in-comparison.kav) | nest | positive | inside a comparison |
| [chain-then-mul](chain-then-mul.kav) | chain | positive | then `mul` |
| [places-in-lambda](places-in-lambda.kav) | places | positive | inside a lambda |
| [mix-for-loop](mix-for-loop.kav) | mix | positive | a running total in a `for` loop |
| [mix-match-guard.cases.toml](../mix-match-guard.cases.toml) | mix | positive, 1 row | the row `add`: worked out in a `match`, with a guard on the sign |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 6 rows | sums that reach each type's ends |
| [misuse-literal-too-big](misuse-literal-too-big.kav) | misuse | negative | 300 for an `Int8` |
| [fails.cases.toml](fails.cases.toml) | fails | failure, 5 rows | sums past each type's ends panic |
| [recipes-playlist-length](recipes-playlist-length.kav) | recipes | positive | a playlist's length in minutes and seconds |
| [recipes-shop-receipt](recipes-shop-receipt.kav) | recipes | positive | a receipt with a running total |
| [recipes-game-scoreboard](recipes-game-scoreboard.kav) | recipes | positive | a scoreboard summed per player |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, 1 row | the row `add`: a constant and a parameter that fit give one result; a known value that always panics is a compile error: [stages-known-methods.cases.toml](../stages-known-methods.cases.toml) |
| [stages-known.cases.toml](../stages-known.cases.toml) | stages | negative, 9 rows | a known overflow or zero divisor, written with the operator, is a compile error (1.8); its running pair is a panic in the limits and ops tables |
| [conformance: operators-in-generic-code](../../../conformance/02-types/operators-in-generic-code.kav) | basic | conformance | already a conformance test, linked, not copied |
