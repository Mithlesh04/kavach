# std.math.sqrt

`math.sqrt(x)` is the square root of a `Float` or a `Float32`, in the same type: exact, rounded once ([14.5](../../../../docs/spec/14-standard-library/05-math.md)). The root of a negative number is `NaN` (5.9).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-square-side](basic-square-side.kav) | basic | positive | sqrt of 2.25 is 1.5 |
| n/a | forms | | one form, `math.sqrt(x)`: std.math has no method form of it |
| n/a | layout | | made by the tool from the other cases |
| [inputs-call-result](inputs-call-result.kav) | inputs | positive | sqrt of a call's result |
| [types-generic-floating](types-generic-floating.kav) | types | positive | a generic T: Floating, Float and Float32 |
| [nest-in-perimeter](nest-in-perimeter.kav) | nest | positive | sqrt inside a product |
| [chain-max](chain-max.kav) | chain | positive | sqrt, then max |
| [places-module-constant](places-module-constant.kav) | places | positive | sqrt in a module constant |
| [mix-tuple-destructuring](mix-tuple-destructuring.kav) | mix | positive | sqrt with tuple destructuring |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 8 rows | zero, one, infinity, negative, NaN, Float32 |
| [misuse-int-argument](misuse-int-argument.kav) | misuse | negative | an Int argument |
| n/a | fails | | gives a float for every float: out of its domain it is inf or NaN, never a panic (5.9) |
| [recipes-root-mean-square](recipes-root-mean-square.kav) | recipes | positive | the root mean square of two samples |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, 1 row | in a module constant and through parameters, the same value |
| [conformance: math-functions](../../../conformance/14-standard-library/math-functions.kav) | basic | conformance | already a conformance test, linked, not copied |
| [conformance: math-sqrt-and-pow-keep-float32](../../../conformance/14-standard-library/math-sqrt-and-pow-keep-float32.kav) | basic | conformance | already a conformance test, linked, not copied |
| [conformance: math-module](../../../conformance/14-standard-library/math-module.kav) | basic | conformance | already a conformance test, linked, not copied |
