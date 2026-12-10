# std.math.round

`math.round(x)`, `math.round(x, places)`, `math.round(x, even: true)` and `math.round(x, places, even: true)` round a `Float` or a `Float32`, in the same type: a half away from zero, or with `even: true` to the even neighbour. They round the exact value `x` holds, so `1.005` (held a little low) rounds to `1.0` at 2 places. `places` below 0 breaks its `require`: a panic, and a compile error when it is known while compiling ([14.5](../../../../docs/spec/14-standard-library/05-math.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-nearest-whole](basic-nearest-whole.kav) | basic | positive | round of 19.6 |
| [forms.cases.toml](forms.cases.toml) | forms | positive, 7 rows | every way to write it, by position and by name |
| n/a | layout | | made by the tool from the other cases |
| [inputs-places-from-a-parameter](inputs-places-from-a-parameter.kav) | inputs | positive | places from a parameter |
| [types-generic-floating](types-generic-floating.kav) | types | positive | a generic T: Floating, Float and Float32 |
| [nest-in-conversion](nest-in-conversion.kav) | nest | positive | round inside Int(...) |
| [chain-clamp](chain-clamp.kav) | chain | positive | round, then clamp |
| [places-in-a-lambda](places-in-a-lambda.kav) | places | positive | round inside a lambda |
| [mix-for-and-if](mix-for-and-if.kav) | mix | positive | round in a for loop with if |
| [mix-match-guard.cases.toml](../mix-match-guard.cases.toml) | mix | positive, 1 row | the row `round`: matched by arms with guards on the result |
| [mix-while-break.cases.toml](../mix-while-break.cases.toml) | mix | positive, 1 row | the row `round`: in a `while` loop that ends with `break` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 11 rows | halves, a decimal held low, infinity, NaN, Float32 |
| [misuse-even-without-name](misuse-even-without-name.kav) | misuse | negative | a Bool where places goes |
| [fails-negative-places-even](fails-negative-places-even.kav) | fails | failure | negative places with even: true |
| [recipes-grade-average](recipes-grade-average.kav) | recipes | positive | a grade average to two places |
| [recipes-convert-prices](recipes-convert-prices.kav) | recipes | positive | prices converted and rounded to cents |
| [recipes-vote-shares](recipes-vote-shares.kav) | recipes | positive | vote shares rounded two ways |
| [stages-known.cases.toml](../stages-known.cases.toml) | stages | negative, 2 rows | a negative `places` known while compiling breaks the contract: a compile error (7.7) |
| [stages-running.cases.toml](../stages-running.cases.toml) | stages | failure, 1 row | the same value through a parameter: a panic |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, 1 row | in a module constant and through parameters, the same value |
| [conformance: math-functions](../../../conformance/14-standard-library/math-functions.kav) | basic | conformance | already a conformance test, linked, not copied |
| [conformance: math-round-floor-and-ceil-of-negatives](../../../conformance/14-standard-library/math-round-floor-and-ceil-of-negatives.kav) | edges | conformance | already a conformance test, linked, not copied |
| [conformance: math-round-half-to-even](../../../conformance/14-standard-library/math-round-half-to-even.kav) | basic | conformance | already a conformance test, linked, not copied |
| [conformance: math-round-to-places](../../../conformance/14-standard-library/math-round-to-places.kav) | basic | conformance | already a conformance test, linked, not copied |
| [conformance: math-round-to-negative-places-panics](../../../conformance/14-standard-library/math-round-to-negative-places-panics.kav) | fails | conformance | already a conformance test, linked, not copied |
