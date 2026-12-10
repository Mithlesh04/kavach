# std.math.gamma

`math.gamma(x)` is the gamma function, `(x - 1)!` for a whole `x`, for `Float` or `Float32`, in the same type: `gamma(5.0)` is `24.0`. At a zero it is infinity with the zero's sign, at a negative whole number `NaN`, and above about 171.6 infinity. It is within a few units in the last place, and for the CPU only ([14.5](../../../../docs/spec/14-standard-library/05-math.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-factorial-of-four](basic-factorial-of-four.kav) | basic | positive | gamma(5.0) is 24.0 |
| [conformance: math-logs-and-exponents](../../../conformance/14-standard-library/math-logs-and-exponents.kav) | basic | conformance | already a conformance test, linked, not copied |
| n/a | forms |  | one argument, written one way; only `abs`, `min`, `max` and `clamp` have a method form too |
| n/a | layout |  | made by the tool from the other cases |
| [inputs-half](inputs-half.kav) | inputs | positive | gamma of 0.5 from a parameter |
| [types-generic-floating.cases.toml](../types-generic-floating.cases.toml) | types | positive, 1 row | in a function generic over `Floating`, for `Float` and `Float32` |
| [nest-in-quotient](nest-in-quotient.kav) | nest | positive | two gammas in a quotient |
| [chain-is-infinite](chain-is-infinite.kav) | chain | positive | gamma, then is_infinite |
| [places-module-constant.cases.toml](../places-module-constant.cases.toml) | places | positive, 1 row | in a module constant |
| [mix-for-loop.cases.toml](../mix-for-loop.cases.toml) | mix | positive, 1 row | in an `if` inside a `for` loop |
| [mix-match-guard.cases.toml](../mix-match-guard.cases.toml) | mix | positive, 1 row | the row `gamma`: matched by arms with guards on the result |
| [mix-while-break.cases.toml](../mix-while-break.cases.toml) | mix | positive, 1 row | the row `gamma`: in a `while` loop that ends with `break` |
| [mix-fail-try-catch.cases.toml](../mix-fail-try-catch.cases.toml) | mix | positive, 1 row | the row `gamma`: a NaN or infinite result fails a `! E` function; `try` passes it on and `catch` gives a fallback |
| [mix-optional-field.cases.toml](../mix-optional-field.cases.toml) | mix | positive, 1 row | the row `gamma`: on a record's `Float?` field, with `if let` and `??` |
| [mix-lambda-closure.cases.toml](../mix-lambda-closure.cases.toml) | mix | positive, 1 row | the row `gamma`: in a lambda that keeps a copy of a local, given to `map` |
| [mix-record-method.cases.toml](../mix-record-method.cases.toml) | mix | positive, 1 row | the row `gamma`: in a record's method, over a frozen list of records |
| [mix-named-defaults.cases.toml](../mix-named-defaults.cases.toml) | mix | positive, 1 row | the row `gamma`: in a function with defaults, called with named arguments |
| [mix-dict-of-tuples.cases.toml](../mix-dict-of-tuples.cases.toml) | mix | positive, 1 row | the row `gamma`: stored as a tuple in a dict, printed whole |
| [mix-union-payload.cases.toml](../mix-union-payload.cases.toml) | mix | positive, 1 row | the row `gamma`: on a union variant's field, in a `match` arm |
| [mix-spawn-wait.cases.toml](../mix-spawn-wait.cases.toml) | mix | positive, 1 row | the row `gamma`: in two spawned tasks, waited for in order |
| [mix-module-constant-example.cases.toml](../mix-module-constant-example.cases.toml) | mix | positive, 1 row | the row `gamma`: in a function with an `example` that reads a module constant |
| [mix-for-continue-block.cases.toml](../mix-for-continue-block.cases.toml) | mix | positive, 1 row | the row `gamma`: in a `for` loop with `continue`, inside a block whose last value is kept |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 8 rows | 1, 2, negative whole numbers, overflow, Float32 zeros |
| [conformance: math-gamma-at-zeros-and-negative-whole-numbers](../../../conformance/14-standard-library/math-gamma-at-zeros-and-negative-whole-numbers.kav) | edges | conformance | already a conformance test, linked, not copied |
| [misuse-int-factorial](misuse-int-factorial.kav) | misuse | negative | an Int argument |
| n/a | fails |  | a float function never panics: past its domain it gives `NaN` or an infinity, in edges.cases.toml |
| [recipes-unit-ball](recipes-unit-ball.kav) | recipes | positive | the volume of a ball of radius 1 in 2 and 3 dimensions, pi ** (n / 2) / gamma(n / 2 + 1) |
| [recipes-half-factorials](recipes-half-factorials.kav) | recipes | positive | factorials between whole numbers |
| [recipes-beta-function](recipes-beta-function.kav) | recipes | positive | the Beta function from gamma |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, 1 row | in a module constant and through parameters, the same value |
