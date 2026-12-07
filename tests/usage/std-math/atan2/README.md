# std.math.atan2

`math.atan2(y, x)` is the angle, in radians from -π to π, of the point `(x, y)` from the x axis, for `Float` or `Float32`, in the same type ([14.5](../../../../docs/spec/14-standard-library/05-math.md)). `y` comes first.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-heading](basic-heading.kav) | basic | positive | the point straight up |
| [conformance: math-angles-exp-and-ln](../../../conformance/14-standard-library/math-angles-exp-and-ln.kav) | basic | conformance | already a conformance test, linked, not copied |
| [forms-named-arguments.cases.toml](../forms-named-arguments.cases.toml) | forms | positive, 1 row | named arguments |
| n/a | layout |  | made by the tool from the other cases |
| [inputs-expressions](inputs-expressions.kav) | inputs | positive | two differences |
| [types-generic-floating.cases.toml](../types-generic-floating.cases.toml) | types | positive, 1 row | in a function generic over `Floating`, for `Float` and `Float32` |
| [nest-in-to-degrees](nest-in-to-degrees.kav) | nest | positive | atan2 inside to_degrees |
| [chain-abs](chain-abs.kav) | chain | positive | atan2, then abs |
| [places-module-constant.cases.toml](../places-module-constant.cases.toml) | places | positive, 1 row | in a module constant |
| [mix-for-loop.cases.toml](../mix-for-loop.cases.toml) | mix | positive, 1 row | in an `if` inside a `for` loop |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | on the axes, a tiny y, Float32 |
| [conformance: math-atan2-covers-every-quarter](../../../conformance/14-standard-library/math-atan2-covers-every-quarter.kav) | edges | conformance | already a conformance test, linked, not copied |
| [misuse-int-arguments](misuse-int-arguments.kav) | misuse | negative | Int coordinates |
| n/a | fails |  | a float function never panics: past its domain it gives `NaN` or an infinity, in edges.cases.toml |
| [recipes-compass-bearing](recipes-compass-bearing.kav) | recipes | positive | a compass bearing from 0 to 360 degrees, from how far east and north a place is |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, 1 row | in a module constant and through parameters, the same value |
