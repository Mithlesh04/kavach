# std.math.tan

`math.tan(x)` is the tangent of an angle `x` in radians, for `Float` or `Float32`, in the same type, within one unit in the last place, the same bits everywhere ([14.5](../../../../docs/spec/14-standard-library/05-math.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-forty-five-degrees](basic-forty-five-degrees.kav) | basic | positive | tan of pi / 4 |
| n/a | forms | | one form, `math.tan(x)`: std.math has no method form of it |
| n/a | layout | | made by the tool from the other cases |
| [inputs-call-result](inputs-call-result.kav) | inputs | positive | tan of to_radians' result |
| [types-generic-floating](types-generic-floating.kav) | types | positive | a generic T: Floating, Float and Float32 |
| [nest-in-quotient](nest-in-quotient.kav) | nest | positive | tan beside sin / cos |
| [chain-clamp](chain-clamp.kav) | chain | positive | tan, then clamp |
| [places-in-a-lambda](places-in-a-lambda.kav) | places | positive | tan inside a lambda |
| [mix-if](mix-if.kav) | mix | positive | tan in an if |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | zero, negative, a half turn, Float32 |
| [misuse-two-arguments](misuse-two-arguments.kav) | misuse | negative | two arguments |
| n/a | fails | | gives a float for every float: out of its domain it is inf or NaN, never a panic (5.9) |
| [recipes-road-grade](recipes-road-grade.kav) | recipes | positive | a road's grade in percent |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, 1 row | in a module constant and through parameters, the same value |

No conformance test checks `tan` yet.
