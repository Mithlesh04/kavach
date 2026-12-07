# std.math.exp

`math.exp(x)` is `e` to the power `x`, for `Float` or `Float32`, in the same type, within one unit in the last place, the same bits everywhere ([14.5](../../../../docs/spec/14-standard-library/05-math.md)). A result past the type's largest is `inf` (2.1).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-one](basic-one.kav) | basic | positive | exp of 1 near e |
| [conformance: math-angles-exp-and-ln](../../../conformance/14-standard-library/math-angles-exp-and-ln.kav) | basic | conformance | already a conformance test, linked, not copied |
| n/a | forms |  | one argument, written one way; only `abs`, `min`, `max` and `clamp` have a method form too |
| n/a | layout |  | made by the tool from the other cases |
| [inputs-expression](inputs-expression.kav) | inputs | positive | exp of a product |
| [types-generic-floating.cases.toml](../types-generic-floating.cases.toml) | types | positive, 1 row | in a function generic over `Floating`, for `Float` and `Float32` |
| [nest-in-ln](nest-in-ln.kav) | nest | positive | exp inside ln |
| [chain-min](chain-min.kav) | chain | positive | exp, then min |
| [places-module-constant.cases.toml](../places-module-constant.cases.toml) | places | positive, 1 row | in a module constant |
| [mix-for-loop.cases.toml](../mix-for-loop.cases.toml) | mix | positive, 1 row | in an `if` inside a `for` loop |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 6 rows | zero, -1, overflow to infinity, far below zero, Float32 |
| [misuse-int-argument](misuse-int-argument.kav) | misuse | negative | an Int argument |
| n/a | fails |  | a float function never panics: past its domain it gives `NaN` or an infinity, in edges.cases.toml |
| [recipes-population](recipes-population.kav) | recipes | positive | 500 cells growing at 10% an hour, continuously, number about 1359 after 10 hours |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, 1 row | in a module constant and through parameters, the same value |
