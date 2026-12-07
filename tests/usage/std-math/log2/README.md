# std.math.log2

`math.log2(x)` is the logarithm to base 2, for `Float` or `Float32`, in the same type: `log2(8.0)` is `3.0`; of 0 it is minus infinity and of a negative number `NaN` ([14.5](../../../../docs/spec/14-standard-library/05-math.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-bits-for-values](basic-bits-for-values.kav) | basic | positive | log2 of 8.0 |
| n/a | forms | | one form, `math.log2(x)`: std.math has no method form of it |
| n/a | layout | | made by the tool from the other cases |
| [inputs-call-result](inputs-call-result.kav) | inputs | positive | log2 of a call's result |
| [types-generic-floating](types-generic-floating.kav) | types | positive | a generic T: Floating, Float and Float32 |
| [nest-in-ceil](nest-in-ceil.kav) | nest | positive | log2 inside ceil |
| [chain-max](chain-max.kav) | chain | positive | log2, then max |
| [places-in-a-require](places-in-a-require.kav) | places | positive | log2 in a require |
| [mix-list-max](mix-list-max.kav) | mix | positive | log2 of a list's optional max |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 6 rows | 1, 0.5, 0, negative, Float32 |
| [misuse-without-use](misuse-without-use.kav) | misuse | negative | math without `use std.math` |
| n/a | fails | | gives a float for every float: out of its domain it is inf or NaN, never a panic (5.9) |
| [recipes-bits-to-store](recipes-bits-to-store.kav) | recipes | positive | bits to store numbers below 1000 |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, 1 row | in a module constant and through parameters, the same value |
| [conformance: math-logs-and-exponents](../../../conformance/14-standard-library/math-logs-and-exponents.kav) | basic | conformance | already a conformance test, linked, not copied |
