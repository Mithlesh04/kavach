# std.math.log10

`math.log10(x)` is the logarithm to base 10, for `Float` or `Float32`, in the same type: `log10(1000.0)` is `3.0`; of 0 it is minus infinity and of a negative number `NaN` ([14.5](../../../../docs/spec/14-standard-library/05-math.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-thousand](basic-thousand.kav) | basic | positive | log10 of 1000.0 |
| n/a | forms | | one form, `math.log10(x)`: std.math has no method form of it |
| n/a | layout | | made by the tool from the other cases |
| [inputs-call-result](inputs-call-result.kav) | inputs | positive | log10 of a ratio |
| [types-generic-floating](types-generic-floating.kav) | types | positive | a generic T: Floating, Float and Float32 |
| [nest-in-floor](nest-in-floor.kav) | nest | positive | log10 inside floor |
| [chain-max](chain-max.kav) | chain | positive | log10, then max |
| [places-in-a-task](places-in-a-task.kav) | places | positive | log10 in a spawned task |
| [mix-if-else](mix-if-else.kav) | mix | positive | log10 with if and else |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 6 rows | 1, 0.1, 0, negative, Float32 |
| [misuse-int-argument](misuse-int-argument.kav) | misuse | negative | an Int argument |
| n/a | fails | | gives a float for every float: out of its domain it is inf or NaN, never a panic (5.9) |
| [recipes-acidity](recipes-acidity.kav) | recipes | positive | pH from a concentration |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, 1 row | in a module constant and through parameters, the same value |
| [conformance: math-roots-logs-and-gamma](../../../conformance/14-standard-library/math-roots-logs-and-gamma.kav) | basic | conformance | already a conformance test, linked, not copied |
