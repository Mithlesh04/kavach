# std.math.sinh

`math.sinh(x)` is the hyperbolic sine, `(exp(x) - exp(-x)) / 2`, for `Float` or `Float32`, in the same type ([14.5](../../../../docs/spec/14-standard-library/05-math.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-one](basic-one.kav) | basic | positive | sinh(1.0) |
| n/a | forms | | one form, `math.sinh(x)`: std.math has no method form of it |
| n/a | layout | | made by the tool from the other cases |
| [inputs-parameter](inputs-parameter.kav) | inputs | positive | sinh is odd |
| [types-generic-floating](types-generic-floating.kav) | types | positive | a generic T: Floating, Float and Float32 |
| [nest-identity](nest-identity.kav) | nest | positive | cosh² - sinh² |
| [chain-is-infinite](chain-is-infinite.kav) | chain | positive | sinh, then is_infinite |
| [places-in-a-lambda](places-in-a-lambda.kav) | places | positive | sinh in the lambda of sum |
| [mix-optional](mix-optional.kav) | mix | positive | sinh behind an optional |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | tiny, overflow, Float32 |
| [misuse-int-argument](misuse-int-argument.kav) | misuse | negative | an Int argument |
| n/a | fails | | gives a float for every float: out of its domain it is inf or NaN, never a panic (5.9) |
| [recipes-cable-length](recipes-cable-length.kav) | recipes | positive | the length of a hanging cable |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, 1 row | in a module constant and through parameters, the same value |
| [conformance: math-hyperbolic-functions](../../../conformance/14-standard-library/math-hyperbolic-functions.kav) | basic | conformance | already a conformance test, linked, not copied |
