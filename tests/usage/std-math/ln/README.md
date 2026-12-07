# std.math.ln

`math.ln(x)` is the natural logarithm, for `Float` or `Float32`, in the same type; `ln` of 0 is minus infinity, of a negative number `NaN` ([14.5](../../../../docs/spec/14-standard-library/05-math.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-one-and-e](basic-one-and-e.kav) | basic | positive | ln of 1 and of e |
| n/a | forms | | one form, `math.ln(x)`: std.math has no method form of it |
| n/a | layout | | made by the tool from the other cases |
| [inputs-call-result](inputs-call-result.kav) | inputs | positive | ln of a call's result |
| [types-generic-floating](types-generic-floating.kav) | types | positive | a generic T: Floating, Float and Float32 |
| [nest-in-exp](nest-in-exp.kav) | nest | positive | ln inside exp |
| [chain-is-infinite](chain-is-infinite.kav) | chain | positive | ln, then is_infinite |
| [places-module-constant](places-module-constant.kav) | places | positive | ln in a module constant |
| [mix-optional](mix-optional.kav) | mix | positive | ln behind an optional |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 6 rows | zero, negative, e squared, Float32 |
| [misuse-log-for-ln](misuse-log-for-ln.kav) | misuse | negative | log with one number |
| n/a | fails | | gives a float for every float: out of its domain it is inf or NaN, never a panic (5.9) |
| [recipes-doubling-time](recipes-doubling-time.kav) | recipes | positive | years to double at 7 percent |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, 1 row | in a module constant and through parameters, the same value |
| [conformance: math-angles-exp-and-ln](../../../conformance/14-standard-library/math-angles-exp-and-ln.kav) | basic | conformance | already a conformance test, linked, not copied |
| [conformance: math-out-of-domain-gives-nan](../../../conformance/14-standard-library/math-out-of-domain-gives-nan.kav) | edges | conformance | already a conformance test, linked, not copied |
