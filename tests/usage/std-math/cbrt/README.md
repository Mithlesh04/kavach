# std.math.cbrt

`math.cbrt(x)` is the cube root, of a negative number too, for `Float` or `Float32`, in the same type: `cbrt(-8.0)` is `-2.0` ([14.5](../../../../docs/spec/14-standard-library/05-math.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-negative-cube](basic-negative-cube.kav) | basic | positive | cbrt of -8.0 |
| [conformance: math-roots-logs-and-gamma](../../../conformance/14-standard-library/math-roots-logs-and-gamma.kav) | basic | conformance | already a conformance test, linked, not copied |
| n/a | forms |  | one argument, written one way; only `abs`, `min`, `max` and `clamp` have a method form too |
| n/a | layout |  | made by the tool from the other cases |
| [inputs-call-result](inputs-call-result.kav) | inputs | positive | cbrt of a volume |
| [types-generic-floating.cases.toml](../types-generic-floating.cases.toml) | types | positive, 1 row | in a function generic over `Floating`, for `Float` and `Float32` |
| [nest-in-product](nest-in-product.kav) | nest | positive | cbrt inside a product |
| [chain-abs](chain-abs.kav) | chain | positive | cbrt, then abs |
| [places-module-constant.cases.toml](../places-module-constant.cases.toml) | places | positive, 1 row | in a module constant |
| [mix-for-loop.cases.toml](../mix-for-loop.cases.toml) | mix | positive, 1 row | in an `if` inside a `for` loop |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | 0, 1, tiny and huge, Float32 |
| [misuse-int-argument](misuse-int-argument.kav) | misuse | negative | an Int argument |
| n/a | fails |  | a float function never panics: past its domain it gives `NaN` or an infinity, in edges.cases.toml |
| [recipes-cube-tank](recipes-cube-tank.kav) | recipes | positive | the side in metres of a cube-shaped tank that holds a number of litres |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, 1 row | in a module constant and through parameters, the same value |
