# std.math.max

`math.max(a, b)` is the method `a.max(b)` (14.2) written as a function: the larger of two numbers of one type, `NaN` when either is `NaN` ([14.5](../../../../docs/spec/14-standard-library/05-math.md)). The method is in [int/max](../../int/max/README.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-higher-score](basic-higher-score.kav) | basic | positive | the higher of two scores |
| [forms-function-and-method](forms-function-and-method.kav) | forms | positive | math.max and the method max |
| n/a | layout | | made by the tool from the other cases |
| [inputs-expressions](inputs-expressions.kav) | inputs | positive | a difference and a literal |
| [types.cases.toml](types.cases.toml) | types | positive, 4 rows | BigInt, UInt16, Int32, Decimal |
| [nest-in-loop](nest-in-loop.kav) | nest | positive | max in a loop's assignment |
| [chain-min](chain-min.kav) | chain | positive | max, then min |
| [places-module-constant](places-module-constant.kav) | places | positive | math.max in a module constant |
| [mix-tuples](mix-tuples.kav) | mix | positive | math.max over a list of tuples |
| [mix-match-guard.cases.toml](../mix-match-guard.cases.toml) | mix | positive, 1 row | the row `max`: matched by arms with guards on the result |
| [mix-while-break.cases.toml](../mix-while-break.cases.toml) | mix | positive, 1 row | the row `max`: in a `while` loop that ends with `break` |
| [mix-optional-field.cases.toml](../mix-optional-field.cases.toml) | mix | positive, 1 row | the row `max`: on a record's `Float?` field, with `if let` and `??` |
| [mix-lambda-closure.cases.toml](../mix-lambda-closure.cases.toml) | mix | positive, 1 row | the row `max`: in a lambda that keeps a copy of a local, given to `map` |
| [mix-record-method.cases.toml](../mix-record-method.cases.toml) | mix | positive, 1 row | the row `max`: in a record's method, over a frozen list of records |
| [mix-named-defaults.cases.toml](../mix-named-defaults.cases.toml) | mix | positive, 1 row | the row `max`: in a function with defaults, called with named arguments |
| [mix-dict-of-tuples.cases.toml](../mix-dict-of-tuples.cases.toml) | mix | positive, 1 row | the row `max`: stored as a tuple in a dict, printed whole |
| [mix-union-payload.cases.toml](../mix-union-payload.cases.toml) | mix | positive, 1 row | the row `max`: on a union variant's field, in a `match` arm |
| [mix-spawn-wait.cases.toml](../mix-spawn-wait.cases.toml) | mix | positive, 1 row | the row `max`: in two spawned tasks, waited for in order |
| [mix-module-constant-example.cases.toml](../mix-module-constant-example.cases.toml) | mix | positive, 1 row | the row `max`: in a function with an `example` that reads a module constant |
| [mix-for-continue-block.cases.toml](../mix-for-continue-block.cases.toml) | mix | positive, 1 row | the row `max`: in a `for` loop with `continue`, inside a block whose last value is kept |
| [mix-int-match-guard.cases.toml](../mix-int-match-guard.cases.toml) | mix | positive, 1 row | the row `max`: matched by literal arms and an arm with a guard |
| [mix-int-fail-catch.cases.toml](../mix-int-fail-catch.cases.toml) | mix | positive, 1 row | the row `max`: in a `! Error` function that fails before a contract would break, caught with a fallback |
| [mix-int-spawn-wait.cases.toml](../mix-int-spawn-wait.cases.toml) | mix | positive, 1 row | the row `max`: in two spawned tasks, waited for in order |
| [mix-int-module-constant-example.cases.toml](../mix-int-module-constant-example.cases.toml) | mix | positive, 1 row | the row `max`: in a function with `require` and an `example` that reads a module constant |
| [mix-int-lambda-closure.cases.toml](../mix-int-lambda-closure.cases.toml) | mix | positive, 1 row | the row `max`: in a lambda that keeps a copy of a local, given to `map` |
| [mix-int-while-break.cases.toml](../mix-int-while-break.cases.toml) | mix | positive, 1 row | the row `max`: the test of an `if` in a `while` loop that ends with `break` |
| [mix-int-record-dict.cases.toml](../mix-int-record-dict.cases.toml) | mix | positive, 1 row | the row `max`: in a record's method, its results stored in a dict |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 7 rows | type ends, equal, infinity, NaN, Float32, Decimal |
| [misuse-three-arguments](misuse-three-arguments.kav) | misuse | negative | three arguments |
| n/a | fails | | it gives one of its two numbers, or NaN: it never fails |
| [recipes-peak-balance](recipes-peak-balance.kav) | recipes | positive | the highest balance reached |
| [recipes-windiest-day](recipes-windiest-day.kav) | recipes | positive | the strongest gust of each day |
| [recipes-best-round](recipes-best-round.kav) | recipes | positive | each team's best round |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, 1 row | in a module constant and through parameters, the same value |
| [conformance: math-abs-min-max-clamp-are-the-methods](../../../conformance/14-standard-library/math-abs-min-max-clamp-are-the-methods.kav) | basic | conformance | already a conformance test, linked, not copied |
