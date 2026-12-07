# std.math.lgamma

`math.lgamma(x)` is the natural logarithm of the absolute value of the gamma function, so `lgamma(n + 1.0)` is `ln(n!)` without `n!` overflowing, for `Float` or `Float32`, in the same type ([14.5](../../../../docs/spec/14-standard-library/05-math.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-log-of-factorial](basic-log-of-factorial.kav) | basic | positive | lgamma(4.0) near ln 6 |
| n/a | forms | | one form, `math.lgamma(x)`: std.math has no method form of it |
| n/a | layout | | made by the tool from the other cases |
| [inputs-call-result](inputs-call-result.kav) | inputs | positive | lgamma of a call's result |
| [types-generic-floating](types-generic-floating.kav) | types | positive | a generic T: Floating, Float and Float32 |
| [nest-in-exp](nest-in-exp.kav) | nest | positive | lgamma inside exp |
| [chain-is-finite](chain-is-finite.kav) | chain | positive | lgamma, then is_finite |
| [places-in-a-lambda](places-in-a-lambda.kav) | places | positive | lgamma inside a lambda |
| [mix-while-loop](mix-while-loop.kav) | mix | positive | lgamma in a while loop's test |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | 3, 0.5, far past gamma's limit, Float32 |
| [misuse-without-use](misuse-without-use.kav) | misuse | negative | math without `use std.math` |
| n/a | fails | | gives a float for every float: out of its domain it is inf or NaN, never a panic (5.9) |
| [recipes-card-hands](recipes-card-hands.kav) | recipes | positive | 5-card hands from 52, through lgamma |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, 1 row | in a module constant and through parameters, the same value |
| [conformance: math-lgamma-of-big-and-negative-numbers](../../../conformance/14-standard-library/math-lgamma-of-big-and-negative-numbers.kav) | edges | conformance | already a conformance test, linked, not copied |
| [conformance: math-roots-logs-and-gamma](../../../conformance/14-standard-library/math-roots-logs-and-gamma.kav) | basic | conformance | already a conformance test, linked, not copied |
