# std.math.fma

`math.fma(a, b, c)` is `a * b + c`, rounded once instead of twice, as the processor's fused multiply-add, for `Float` or `Float32`, in the same type ([14.5](../../../../docs/spec/14-standard-library/05-math.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-price-times-count-plus-fee](basic-price-times-count-plus-fee.kav) | basic | positive | 2.5 * 4.0 + 1.5 |
| [conformance: math-fma-rounds-once](../../../conformance/14-standard-library/math-fma-rounds-once.kav) | basic | conformance | already a conformance test, linked, not copied |
| [conformance: math-fma-of-float32-rounds-once](../../../conformance/14-standard-library/math-fma-of-float32-rounds-once.kav) | basic | conformance | already a conformance test, linked, not copied |
| [forms-named-arguments.cases.toml](../forms-named-arguments.cases.toml) | forms | positive, 1 row | named arguments |
| n/a | layout |  | made by the tool from the other cases |
| [inputs-parameters](inputs-parameters.kav) | inputs | positive | all three from parameters |
| [types-generic-floating.cases.toml](../types-generic-floating.cases.toml) | types | positive, 1 row | in a function generic over `Floating`, for `Float` and `Float32` |
| [nest-in-fma](nest-in-fma.kav) | nest | positive | fma inside fma |
| [chain-max](chain-max.kav) | chain | positive | fma, then max |
| [places-module-constant.cases.toml](../places-module-constant.cases.toml) | places | positive, 1 row | in a module constant |
| [mix-for-loop.cases.toml](../mix-for-loop.cases.toml) | mix | positive, 1 row | in an `if` inside a `for` loop |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | exact halves, infinities, Float32 |
| [misuse-two-arguments](misuse-two-arguments.kav) | misuse | negative | c left out |
| n/a | fails |  | a float function never panics: past its domain it gives `NaN` or an infinity, in edges.cases.toml |
| [recipes-dot-product](recipes-dot-product.kav) | recipes | positive | a dot product adds each pair's product with fma, one rounding per step |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, 1 row | in a module constant and through parameters, the same value |
