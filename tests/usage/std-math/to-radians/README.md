# std.math.to_radians

`math.to_radians(x)` turns an angle in degrees into radians by one multiplication by `pi / 180`, rounded once, for `Float` or `Float32`, in the same type ([14.5](../../../../docs/spec/14-standard-library/05-math.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-right-angle](basic-right-angle.kav) | basic | positive | 90 degrees near pi / 2 |
| n/a | forms | | one form, `math.to_radians(x)`: std.math has no method form of it |
| n/a | layout | | made by the tool from the other cases |
| [inputs-call-result](inputs-call-result.kav) | inputs | positive | to_radians of a call's result |
| [types-generic-floating](types-generic-floating.kav) | types | positive | a generic T: Floating, Float and Float32 |
| [nest-in-cos](nest-in-cos.kav) | nest | positive | to_radians inside cos |
| [chain-to-degrees](chain-to-degrees.kav) | chain | positive | there and back |
| [places-module-constant](places-module-constant.kav) | places | positive | to_radians in a module constant |
| [mix-for-loop](mix-for-loop.kav) | mix | positive | to_radians in a for loop |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 7 rows | zeros, a negative and a whole turn, infinity, NaN, Float32 |
| [misuse-int-argument](misuse-int-argument.kav) | misuse | negative | whole degrees as an Int |
| n/a | fails | | gives a float for every float: out of its domain it is inf or NaN, never a panic (5.9) |
| [recipes-point-on-a-circle](recipes-point-on-a-circle.kav) | recipes | positive | a point at 30 degrees |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, 1 row | in a module constant and through parameters, the same value |
| [conformance: math-degrees-and-radians](../../../conformance/14-standard-library/math-degrees-and-radians.kav) | basic | conformance | already a conformance test, linked, not copied |
