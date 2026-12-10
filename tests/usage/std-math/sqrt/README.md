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
| [mix-match-guard.cases.toml](../mix-match-guard.cases.toml) | mix | positive, 1 row | the row `sqrt`: matched by arms with guards on the result |
| [mix-while-break.cases.toml](../mix-while-break.cases.toml) | mix | positive, 1 row | the row `sqrt`: in a `while` loop that ends with `break` |
| [mix-fail-try-catch.cases.toml](../mix-fail-try-catch.cases.toml) | mix | positive, 1 row | the row `sqrt`: a NaN or infinite result fails a `! E` function; `try` passes it on and `catch` gives a fallback |
| [mix-optional-field.cases.toml](../mix-optional-field.cases.toml) | mix | positive, 1 row | the row `sqrt`: on a record's `Float?` field, with `if let` and `??` |
| [mix-lambda-closure.cases.toml](../mix-lambda-closure.cases.toml) | mix | positive, 1 row | the row `sqrt`: in a lambda that keeps a copy of a local, given to `map` |
| [mix-record-method.cases.toml](../mix-record-method.cases.toml) | mix | positive, 1 row | the row `sqrt`: in a record's method, over a frozen list of records |
| [mix-named-defaults.cases.toml](../mix-named-defaults.cases.toml) | mix | positive, 1 row | the row `sqrt`: in a function with defaults, called with named arguments |
| [mix-dict-of-tuples.cases.toml](../mix-dict-of-tuples.cases.toml) | mix | positive, 1 row | the row `sqrt`: stored as a tuple in a dict, printed whole |
| [mix-union-payload.cases.toml](../mix-union-payload.cases.toml) | mix | positive, 1 row | the row `sqrt`: on a union variant's field, in a `match` arm |
| [mix-spawn-wait.cases.toml](../mix-spawn-wait.cases.toml) | mix | positive, 1 row | the row `sqrt`: in two spawned tasks, waited for in order |
| [mix-module-constant-example.cases.toml](../mix-module-constant-example.cases.toml) | mix | positive, 1 row | the row `sqrt`: in a function with an `example` that reads a module constant |
| [mix-for-continue-block.cases.toml](../mix-for-continue-block.cases.toml) | mix | positive, 1 row | the row `sqrt`: in a `for` loop with `continue`, inside a block whose last value is kept |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 8 rows | zero, one, infinity, negative, NaN, Float32 |
| [misuse-int-argument](misuse-int-argument.kav) | misuse | negative | an Int argument |
| n/a | fails | | gives a float for every float: out of its domain it is inf or NaN, never a panic (5.9) |
| [recipes-root-mean-square](recipes-root-mean-square.kav) | recipes | positive | the root mean square of two samples |
| [recipes-score-spread](recipes-score-spread.kav) | recipes | positive | the spread of a group's scores |
| [recipes-quadratic-roots](recipes-quadratic-roots.kav) | recipes | positive | a quadratic's real roots |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, 1 row | in a module constant and through parameters, the same value |
| [conformance: math-functions](../../../conformance/14-standard-library/math-functions.kav) | basic | conformance | already a conformance test, linked, not copied |
| [conformance: math-sqrt-and-pow-keep-float32](../../../conformance/14-standard-library/math-sqrt-and-pow-keep-float32.kav) | basic | conformance | already a conformance test, linked, not copied |
| [conformance: math-module](../../../conformance/14-standard-library/math-module.kav) | basic | conformance | already a conformance test, linked, not copied |
| [conformance: number-bounds-do-arithmetic](../../../conformance/02-types/number-bounds-do-arithmetic.kav) | types | conformance | already a conformance test, linked, not copied: `length(Float32(3.0), Float32(4.0))` of 2.9 |
