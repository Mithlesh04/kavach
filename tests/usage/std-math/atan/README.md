# std.math.atan

`math.atan(x)` is the angle, in radians, whose tangent is `x`, for `Float` or `Float32`, in the same type ([14.5](../../../../docs/spec/14-standard-library/05-math.md)). The angle of a point is `math.atan2(y, x)`.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-slope-of-one](basic-slope-of-one.kav) | basic | positive | atan of 1 |
| n/a | forms |  | one argument, written one way; only `abs`, `min`, `max` and `clamp` have a method form too |
| n/a | layout |  | made by the tool from the other cases |
| [inputs-expression](inputs-expression.kav) | inputs | positive | atan of rise over run |
| [types-generic-floating.cases.toml](../types-generic-floating.cases.toml) | types | positive, 1 row | in a function generic over `Floating`, for `Float` and `Float32` |
| [nest-four-times](nest-four-times.kav) | nest | positive | atan inside a product |
| [chain-abs](chain-abs.kav) | chain | positive | atan, then abs |
| [places-module-constant.cases.toml](../places-module-constant.cases.toml) | places | positive, 1 row | in a module constant |
| [mix-for-loop.cases.toml](../mix-for-loop.cases.toml) | mix | positive, 1 row | in an `if` inside a `for` loop |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | zero, huge numbers, Float32 |
| [misuse-two-arguments](misuse-two-arguments.kav) | misuse | negative | two numbers: that is atan2 |
| n/a | fails |  | a float function never panics: past its domain it gives `NaN` or an infinity, in edges.cases.toml |
| [recipes-road-grade](recipes-road-grade.kav) | recipes | positive | a road's grade in percent becomes its angle in whole degrees |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, 1 row | in a module constant and through parameters, the same value |

No conformance test checks `atan` yet.
