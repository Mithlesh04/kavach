# float.min

`x.min(y)` gives the smaller of two floats of one type, and `NaN` when either is `NaN`, as IEEE 754 says ([14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md)). Whole numbers have their own `min` in [int/min](../../int/min/README.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-cooler-reading](basic-cooler-reading.kav) | basic | positive | the smaller of two readings |
| [forms-function](forms-function.kav) | forms | positive | method and `math` function forms |
| n/a | layout | | made by the tool from the other cases |
| [inputs-expression-argument](inputs-expression-argument.kav) | inputs | positive | an expression as the argument |
| [types-float32](types-float32.kav) | types | positive | on a `Float32` |
| [nest-in-division](nest-in-division.kav) | nest | positive | min inside a division |
| [chain-then-max](chain-then-max.kav) | chain | positive | min, then max |
| [places-module-constant](places-module-constant.kav) | places | positive | in a module constant |
| [mix-for-loop](mix-for-loop.kav) | mix | positive | a for loop keeps the lowest reading, starting from infinity |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 6 rows | infinities, the smallest values, equal values |
| [misuse-int-argument](misuse-int-argument.kav) | misuse | negative | an `Int` argument for a `Float` |
| n/a | fails | | min never panics |
| [recipes-capped-shipping](recipes-capped-shipping.kav) | recipes | positive | shipping costs 2.0 a kilo, capped at 10.0 |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, 1 row (`min`) | the same result for a constant and for a parameter |
| [conformance: float-min-max-and-clamp](../../../conformance/14-standard-library/float-min-max-and-clamp.kav) | basic | conformance | already a conformance test, linked, not copied |
| [conformance: min-max-and-clamp-give-nan-for-nan](../../../conformance/14-standard-library/min-max-and-clamp-give-nan-for-nan.kav) | edges | conformance | already a conformance test, linked, not copied |
