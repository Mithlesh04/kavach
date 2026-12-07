# std.math.log

`math.log(x, base)` is the logarithm of `x` to base `base`, for `Float` or `Float32`, in the same type. Base 2 and base 10 give `log2(x)` and `log10(x)`; any other base is `ln(x) / ln(base)`, two roundings, so it may be one unit in the last place off: `log(243.0, 3.0)` is `5.0`. Of 0 it is minus infinity and of a negative number `NaN`. It is for the CPU only ([14.5](../../../../docs/spec/14-standard-library/05-math.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-power-of-three](basic-power-of-three.kav) | basic | positive | log of 243 to base 3 |
| n/a | forms | | the base by name is in inputs-base-by-name; std.math has no method form |
| n/a | layout | | made by the tool from the other cases |
| [inputs-base-by-name](inputs-base-by-name.kav) | inputs | positive | the base by name, from a parameter |
| [types-generic-floating](types-generic-floating.kav) | types | positive | a generic T: Floating, Float and Float32 |
| [nest-in-ceil](nest-in-ceil.kav) | nest | positive | log inside ceil |
| [chain-near](chain-near.kav) | chain | positive | log, then near |
| [places-in-a-lambda](places-in-a-lambda.kav) | places | positive | log inside a lambda |
| [mix-record-field](mix-record-field.kav) | mix | positive | log of a record's field |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 6 rows | bases 2 and 10, 1, 0, negative, Float32 |
| [misuse-int-base](misuse-int-base.kav) | misuse | negative | an Int base |
| n/a | fails | | gives a float for every float: out of its domain it is inf or NaN, never a panic (5.9) |
| [recipes-tree-levels](recipes-tree-levels.kav) | recipes | positive | levels of a tree of fan-out 100 |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, 1 row | in a module constant and through parameters, the same value |
| [conformance: math-logs-and-exponents](../../../conformance/14-standard-library/math-logs-and-exponents.kav) | basic | conformance | already a conformance test, linked, not copied |
