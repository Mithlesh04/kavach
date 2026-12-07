# float.max

`x.max(y)` gives the larger of two floats of one type, and `NaN` when either is `NaN`, as IEEE 754 says ([14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md)). Whole numbers have their own `max` in [int/max](../../int/max/README.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-best-score](basic-best-score.kav) | basic | positive | the larger of two scores |
| [forms-function](forms-function.kav) | forms | positive | method and `math` function forms |
| n/a | layout | | made by the tool from the other cases |
| [inputs-call-argument](inputs-call-argument.kav) | inputs | positive | a call's result as the argument |
| [types-float32](types-float32.kav) | types | positive | on a `Float32` |
| [nest-in-list](nest-in-list.kav) | nest | positive | max inside a list literal |
| [chain-then-min](chain-then-min.kav) | chain | positive | max, then min |
| [places-match-arm](places-match-arm.kav) | places | positive | in a `match` arm |
| [mix-for-loop](mix-for-loop.kav) | mix | positive | a for loop keeps the highest score, starting from minus infinity |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 6 rows | infinities, the smallest values, equal values |
| [misuse-mixed-float-types](misuse-mixed-float-types.kav) | misuse | negative | a `Float` argument for a `Float32` |
| n/a | fails | | max never panics |
| [recipes-no-negative-balance](recipes-no-negative-balance.kav) | recipes | positive | a refund never takes a balance below zero |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, 1 row (`max`) | the same result for a constant and for a parameter |
| [conformance: float-min-max-and-clamp](../../../conformance/14-standard-library/float-min-max-and-clamp.kav) | basic | conformance | already a conformance test, linked, not copied |
| [conformance: min-max-and-clamp-give-nan-for-nan](../../../conformance/14-standard-library/min-max-and-clamp-give-nan-for-nan.kav) | edges | conformance | already a conformance test, linked, not copied |
