# std.math.sin

`math.sin(x)` is the sine of an angle `x` in radians, for `Float` or `Float32`, in the same type: `math.sin(math.pi / 2.0)` is `1.0`. It is Kavach's own code, the same bits on every system, within one unit in the last place: `math.sin(1e22)` is `-0.8522008497671888` everywhere ([14.5](../../../../docs/spec/14-standard-library/05-math.md), [2.1](../../../../docs/spec/02-types/01-built-in-types.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-thirty-degrees](basic-thirty-degrees.kav) | basic | positive | sin of pi / 6 |
| n/a | forms | | one form, `math.sin(x)`: std.math has no method form of it |
| n/a | layout | | made by the tool from the other cases |
| [inputs-parameter](inputs-parameter.kav) | inputs | positive | the angle from a parameter |
| [types-generic-floating](types-generic-floating.kav) | types | positive | a generic T: Floating, Float and Float32 |
| [nest-in-sum](nest-in-sum.kav) | nest | positive | sin squared plus cos squared |
| [chain-abs](chain-abs.kav) | chain | positive | sin, then abs |
| [places-in-a-task](places-in-a-task.kav) | places | positive | sin in a spawned task |
| [mix-record-method](mix-record-method.kav) | mix | positive | sin in a record's method |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | zero, quarter and half turns, Float32 |
| [misuse-int-degrees](misuse-int-degrees.kav) | misuse | negative | an Int of degrees |
| n/a | fails | | gives a float for every float: out of its domain it is inf or NaN, never a panic (5.9) |
| [recipes-ramp-height](recipes-ramp-height.kav) | recipes | positive | how high a ramp rises |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, 1 row | in a module constant and through parameters, the same value |
| [conformance: math-angles-exp-and-ln](../../../conformance/14-standard-library/math-angles-exp-and-ln.kav) | basic | conformance | already a conformance test, linked, not copied |
| [conformance: math-degrees-and-radians](../../../conformance/14-standard-library/math-degrees-and-radians.kav) | basic | conformance | already a conformance test, linked, not copied |
| [conformance: floats-give-the-same-bits-everywhere](../../../conformance/02-types/floats-give-the-same-bits-everywhere.kav) | basic | conformance | already a conformance test, linked, not copied |
