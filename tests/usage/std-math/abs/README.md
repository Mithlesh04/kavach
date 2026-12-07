# std.math.abs

`math.abs(x)` is the method `x.abs()` (14.2) written as a function, for every number type it takes, and the same in every way: overflow, `NaN` and the type it gives. `math.abs(-3)` is `3` ([14.5](../../../../docs/spec/14-standard-library/05-math.md)). The method is in [int/abs](../../int/abs/README.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-floors-apart](basic-floors-apart.kav) | basic | positive | abs of a difference |
| [conformance: math-abs-min-max-clamp-are-the-methods](../../../conformance/14-standard-library/math-abs-min-max-clamp-are-the-methods.kav) | basic | conformance | already a conformance test, linked, not copied |
| [forms-method](forms-method.kav) | forms | positive | math.abs(x) and the method x.abs() are two ways to write the same thing |
| n/a | layout |  | made by the tool from the other cases |
| [inputs-call-result](inputs-call-result.kav) | inputs | positive | abs of a call's result |
| [types-generic-floating.cases.toml](../types-generic-floating.cases.toml) | types | positive, 1 row | in a function generic over `Floating`, for `Float` and `Float32` |
| [nest-in-sum](nest-in-sum.kav) | nest | positive | abs inside a lambda of sum |
| [chain-is-even](chain-is-even.kav) | chain | positive | abs, then is_even |
| [places-module-constant.cases.toml](../places-module-constant.cases.toml) | places | positive, 1 row | in a module constant |
| [mix-for-loop.cases.toml](../mix-for-loop.cases.toml) | mix | positive, 1 row | in an `if` inside a `for` loop |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 7 rows | near the smallest Int, zero, the largest UInt64, infinity, NaN, Float32, Decimal |
| [misuse-two-arguments](misuse-two-arguments.kav) | misuse | negative | two arguments |
| [fails.cases.toml](fails.cases.toml) | fails | failure, 3 rows | the smallest signed value |
| [conformance: math-abs-of-the-smallest-int8-panics](../../../conformance/14-standard-library/math-abs-of-the-smallest-int8-panics.kav) | fails | conformance | already a conformance test, linked, not copied |
| [recipes-largest-swing](recipes-largest-swing.kav) | recipes | positive | the largest change between two readings in a row, up or down, is found with math.abs |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, 1 row | in a module constant and through parameters, the same value |
