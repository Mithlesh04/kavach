# std.math.clamp

`math.clamp(x, lo, hi)` is the method `x.clamp(lo, hi)` (14.2) written as a function: `x` limited to `lo..=hi`, `NaN` when any of them is, and `lo` above `hi` breaks its contract, a panic. `math.clamp(15, 0, 10)` is `10` ([14.5](../../../../docs/spec/14-standard-library/05-math.md)). The method is in [int/clamp](../../int/clamp/README.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-volume](basic-volume.kav) | basic | positive | a volume kept from 0 to 10 |
| [conformance: math-abs-min-max-clamp-are-the-methods](../../../conformance/14-standard-library/math-abs-min-max-clamp-are-the-methods.kav) | basic | conformance | already a conformance test, linked, not copied |
| [forms-method](forms-method.kav) | forms | positive | math.clamp(x, lo, hi) and the method x.clamp(lo, hi) are two ways to write the same thing |
| [forms-named-arguments.cases.toml](../forms-named-arguments.cases.toml) | forms | positive, 1 row | named arguments |
| n/a | layout |  | made by the tool from the other cases |
| [inputs-named-limits](inputs-named-limits.kav) | inputs | positive | lo and hi by name |
| [types-generic-floating.cases.toml](../types-generic-floating.cases.toml) | types | positive, 1 row | in a function generic over `Floating`, for `Float` and `Float32` |
| [nest-in-product](nest-in-product.kav) | nest | positive | clamp inside a product |
| [chain-is-even](chain-is-even.kav) | chain | positive | clamp, then is_even |
| [places-module-constant.cases.toml](../places-module-constant.cases.toml) | places | positive, 1 row | in a module constant |
| [mix-for-loop.cases.toml](../mix-for-loop.cases.toml) | mix | positive, 1 row | in an `if` inside a `for` loop |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 6 rows | at the limits, lo = hi, infinity, NaN, Float32 |
| [misuse-mixed-types](misuse-mixed-types.kav) | misuse | negative | an Int8 with Int limits |
| [fails-limits-swapped](fails-limits-swapped.kav) | fails | failure | lo above hi on floats |
| [conformance: math-clamp-with-lo-above-hi-panics](../../../conformance/14-standard-library/math-clamp-with-lo-above-hi-panics.kav) | fails | conformance | already a conformance test, linked, not copied |
| [recipes-slider-percent](recipes-slider-percent.kav) | recipes | positive | raw slider values are kept to a percentage from 0 to 100 |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, 1 row | in a module constant and through parameters, the same value |
