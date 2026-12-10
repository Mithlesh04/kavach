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
| [mix-match-guard.cases.toml](../mix-match-guard.cases.toml) | mix | positive, 1 row | the row `ln`: matched by arms with guards on the result |
| [mix-while-break.cases.toml](../mix-while-break.cases.toml) | mix | positive, 1 row | the row `ln`: in a `while` loop that ends with `break` |
| [mix-fail-try-catch.cases.toml](../mix-fail-try-catch.cases.toml) | mix | positive, 1 row | the row `ln`: a NaN or infinite result fails a `! E` function; `try` passes it on and `catch` gives a fallback |
| [mix-optional-field.cases.toml](../mix-optional-field.cases.toml) | mix | positive, 1 row | the row `ln`: on a record's `Float?` field, with `if let` and `??` |
| [mix-lambda-closure.cases.toml](../mix-lambda-closure.cases.toml) | mix | positive, 1 row | the row `ln`: in a lambda that keeps a copy of a local, given to `map` |
| [mix-record-method.cases.toml](../mix-record-method.cases.toml) | mix | positive, 1 row | the row `ln`: in a record's method, over a frozen list of records |
| [mix-named-defaults.cases.toml](../mix-named-defaults.cases.toml) | mix | positive, 1 row | the row `ln`: in a function with defaults, called with named arguments |
| [mix-dict-of-tuples.cases.toml](../mix-dict-of-tuples.cases.toml) | mix | positive, 1 row | the row `ln`: stored as a tuple in a dict, printed whole |
| [mix-union-payload.cases.toml](../mix-union-payload.cases.toml) | mix | positive, 1 row | the row `ln`: on a union variant's field, in a `match` arm |
| [mix-spawn-wait.cases.toml](../mix-spawn-wait.cases.toml) | mix | positive, 1 row | the row `ln`: in two spawned tasks, waited for in order |
| [mix-module-constant-example.cases.toml](../mix-module-constant-example.cases.toml) | mix | positive, 1 row | the row `ln`: in a function with an `example` that reads a module constant |
| [mix-for-continue-block.cases.toml](../mix-for-continue-block.cases.toml) | mix | positive, 1 row | the row `ln`: in a `for` loop with `continue`, inside a block whose last value is kept |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 6 rows | zero, negative, e squared, Float32 |
| [misuse-log-for-ln](misuse-log-for-ln.kav) | misuse | negative | log with one number |
| n/a | fails | | gives a float for every float: out of its domain it is inf or NaN, never a panic (5.9) |
| [recipes-doubling-time](recipes-doubling-time.kav) | recipes | positive | years to double at 7 percent |
| [recipes-log-returns](recipes-log-returns.kav) | recipes | positive | daily log returns that add up |
| [recipes-text-entropy](recipes-text-entropy.kav) | recipes | positive | the entropy of a text |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, 1 row | in a module constant and through parameters, the same value |
| [conformance: math-angles-exp-and-ln](../../../conformance/14-standard-library/math-angles-exp-and-ln.kav) | basic | conformance | already a conformance test, linked, not copied |
| [conformance: math-out-of-domain-gives-nan](../../../conformance/14-standard-library/math-out-of-domain-gives-nan.kav) | edges | conformance | already a conformance test, linked, not copied |
