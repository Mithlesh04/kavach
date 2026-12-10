# int.max

`x.max(y)` gives the larger of two whole numbers of one type ([14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md)). Floats have their own `max`, with the `NaN` rule, in [float/max](../../float/max/README.md); `math.max(a, b)` is in [std-math/max](../../std-math/max/README.md). A list's largest item is `items.max()`, another item.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-higher-bid](basic-higher-bid.kav) | basic | positive | the larger of 120 and 150 |
| [conformance: number-methods](../../../conformance/14-standard-library/number-methods.kav) | basic | conformance | already a conformance test, linked, not copied |
| [conformance: float-min-max-and-clamp](../../../conformance/14-standard-library/float-min-max-and-clamp.kav) | basic | conformance | already a conformance test, linked, not copied |
| [forms-method-and-function](forms-method-and-function.kav) | forms | positive | `x.max(y)` and `math.max(x, y)` |
| n/a | layout | | made by the tool from the other cases |
| [inputs-call-result](inputs-call-result.kav) | inputs | positive | a call's result as the argument |
| [types.cases.toml](types.cases.toml) | types | positive, 11 rows | each whole-number type |
| [nest-in-sum](nest-in-sum.kav) | nest | positive | max inside a sum |
| [chain-then-min](chain-then-min.kav) | chain | positive | max, then min |
| [places-in-a-lambda](places-in-a-lambda.kav) | places | positive | inside `map`'s lambda |
| [mix-in-a-for-loop](mix-in-a-for-loop.kav) | mix | positive | the best score in a `for` loop |
| [mix-match-guard.cases.toml](../mix-match-guard.cases.toml) | mix | positive, 1 row | the row `max`: worked out in a `match`, with a guard on the sign |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 7 rows | each type's ends, equal values, a range |
| [misuse-no-argument](misuse-no-argument.kav) | misuse | negative | max with no argument |
| n/a | fails | | max never fails |
| [recipes-minimum-shipping](recipes-minimum-shipping.kav) | recipes | positive | a shipping cost with a lowest charge |
| [recipes-queue-peak](recipes-queue-peak.kav) | recipes | positive | the longest queue at each desk |
| [recipes-login-streak](recipes-login-streak.kav) | recipes | positive | each user's longest login streak |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, 1 row | the row `max`: knowing the value while compiling changes nothing |
