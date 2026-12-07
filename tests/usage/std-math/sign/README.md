# std.math.sign

`math.sign(x)` is `-1.0`, `0.0` or `1.0`, as `x` is below, at or above zero, for `Float` or `Float32`, in the same type, as WGSL's `sign`: both zeros give `0.0`, and `NaN` gives `NaN` ([14.5](../../../../docs/spec/14-standard-library/05-math.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-direction-of-change](basic-direction-of-change.kav) | basic | positive | sign of -12.5 |
| n/a | forms | | one form, `math.sign(x)`: std.math has no method form of it |
| n/a | layout | | made by the tool from the other cases |
| [inputs-expression](inputs-expression.kav) | inputs | positive | sign of a difference |
| [types-generic-floating](types-generic-floating.kav) | types | positive | a generic T: Floating, Float and Float32 |
| [nest-in-product](nest-in-product.kav) | nest | positive | sign inside a product |
| [chain-max](chain-max.kav) | chain | positive | sign, then max |
| [places-in-a-lambda](places-in-a-lambda.kav) | places | positive | sign inside a lambda |
| [mix-count](mix-count.kav) | mix | positive | sign in the test of count |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 6 rows | infinities, the smallest numbers, Float32 zero |
| [misuse-int-result](misuse-int-result.kav) | misuse | negative | its Float given to an Int |
| n/a | fails | | gives a float for every float: out of its domain it is inf or NaN, never a panic (5.9) |
| [recipes-step-toward](recipes-step-toward.kav) | recipes | positive | a piece steps toward its target |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, 1 row | in a module constant and through parameters, the same value |
| [conformance: math-trunc-sign-and-copysign](../../../conformance/14-standard-library/math-trunc-sign-and-copysign.kav) | basic | conformance | already a conformance test, linked, not copied |
