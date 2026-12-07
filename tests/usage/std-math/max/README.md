# std.math.max

`math.max(a, b)` is the method `a.max(b)` (14.2) written as a function: the larger of two numbers of one type, `NaN` when either is `NaN` ([14.5](../../../../docs/spec/14-standard-library/05-math.md)). The method is in [int/max](../../int/max/README.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-higher-score](basic-higher-score.kav) | basic | positive | the higher of two scores |
| [forms-function-and-method](forms-function-and-method.kav) | forms | positive | math.max and the method max |
| n/a | layout | | made by the tool from the other cases |
| [inputs-expressions](inputs-expressions.kav) | inputs | positive | a difference and a literal |
| [types.cases.toml](types.cases.toml) | types | positive, 4 rows | BigInt, UInt16, Int32, Decimal |
| [nest-in-loop](nest-in-loop.kav) | nest | positive | max in a loop's assignment |
| [chain-min](chain-min.kav) | chain | positive | max, then min |
| [places-module-constant](places-module-constant.kav) | places | positive | math.max in a module constant |
| [mix-tuples](mix-tuples.kav) | mix | positive | math.max over a list of tuples |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 7 rows | type ends, equal, infinity, NaN, Float32, Decimal |
| [misuse-three-arguments](misuse-three-arguments.kav) | misuse | negative | three arguments |
| n/a | fails | | it gives one of its two numbers, or NaN: it never fails |
| [recipes-peak-balance](recipes-peak-balance.kav) | recipes | positive | the highest balance reached |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, 1 row | in a module constant and through parameters, the same value |
| [conformance: math-abs-min-max-clamp-are-the-methods](../../../conformance/14-standard-library/math-abs-min-max-clamp-are-the-methods.kav) | basic | conformance | already a conformance test, linked, not copied |
