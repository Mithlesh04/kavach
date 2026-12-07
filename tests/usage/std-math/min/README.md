# std.math.min

`math.min(a, b)` is the method `a.min(b)` (14.2) written as a function: the smaller of two numbers of one type, `NaN` when either is `NaN`. `math.min(2.5, 1.0)` is `1.0` ([14.5](../../../../docs/spec/14-standard-library/05-math.md)). The method is in [int/min](../../int/min/README.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-cheaper-price](basic-cheaper-price.kav) | basic | positive | the cheaper of two prices |
| [forms-function-and-method](forms-function-and-method.kav) | forms | positive | math.min and the method min |
| n/a | layout | | made by the tool from the other cases |
| [inputs-call-results](inputs-call-results.kav) | inputs | positive | two call results |
| [types.cases.toml](types.cases.toml) | types | positive, 4 rows | BigInt, UInt16, Int32, Decimal |
| [nest-in-min](nest-in-min.kav) | nest | positive | min inside min |
| [chain-abs](chain-abs.kav) | chain | positive | min, then abs |
| [places-in-a-lambda](places-in-a-lambda.kav) | places | positive | math.min inside a lambda |
| [mix-optional](mix-optional.kav) | mix | positive | math.min with an optional |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 7 rows | type ends, equal, infinity, NaN, Float32, Decimal |
| [misuse-mixed-types](misuse-mixed-types.kav) | misuse | negative | an Int and a Float |
| n/a | fails | | it gives one of its two numbers, or NaN: it never fails |
| [recipes-capped-discount](recipes-capped-discount.kav) | recipes | positive | a discount capped at 1500 cents |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, 1 row | in a module constant and through parameters, the same value |
| [conformance: math-abs-min-max-clamp-are-the-methods](../../../conformance/14-standard-library/math-abs-min-max-clamp-are-the-methods.kav) | basic | conformance | already a conformance test, linked, not copied |
| [conformance: math-min-takes-numbers](../../../conformance/14-standard-library/math-min-takes-numbers.kav) | misuse | conformance | already a conformance test, linked, not copied |
