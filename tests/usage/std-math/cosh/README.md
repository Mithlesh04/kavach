# std.math.cosh

`math.cosh(x)` is the hyperbolic cosine, `(exp(x) + exp(-x)) / 2`, for `Float` or `Float32`, in the same type: `cosh(0.0)` is `1.0` ([14.5](../../../../docs/spec/14-standard-library/05-math.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-one](basic-one.kav) | basic | positive | cosh(1.0) |
| [conformance: math-hyperbolic-functions](../../../conformance/14-standard-library/math-hyperbolic-functions.kav) | basic | conformance | already a conformance test, linked, not copied |
| n/a | forms |  | one argument, written one way; only `abs`, `min`, `max` and `clamp` have a method form too |
| n/a | layout |  | made by the tool from the other cases |
| [inputs-expression](inputs-expression.kav) | inputs | positive | cosh of a quotient |
| [types-generic-floating.cases.toml](../types-generic-floating.cases.toml) | types | positive, 1 row | in a function generic over `Floating`, for `Float` and `Float32` |
| [nest-in-difference](nest-in-difference.kav) | nest | positive | cosh - sinh |
| [chain-min](chain-min.kav) | chain | positive | cosh, then min |
| [places-module-constant.cases.toml](../places-module-constant.cases.toml) | places | positive, 1 row | in a module constant |
| [mix-for-loop.cases.toml](../mix-for-loop.cases.toml) | mix | positive, 1 row | in an `if` inside a `for` loop |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | -0, an even function, overflow, Float32 |
| [misuse-without-use](misuse-without-use.kav) | misuse | negative | math without `use std.math` |
| n/a | fails |  | a float function never panics: past its domain it gives `NaN` or an infinity, in edges.cases.toml |
| [recipes-cable-sag](recipes-cable-sag.kav) | recipes | positive | how far a hanging cable sags in its middle, from the catenary a * cosh(x / a) |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, 1 row | in a module constant and through parameters, the same value |
