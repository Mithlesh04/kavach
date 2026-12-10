# std.math.abs

`math.abs(x)` is the method `x.abs()` (14.2) written as a function, for every number type it takes, and the same in every way: overflow, `NaN` and the type it gives. `math.abs(-3)` is `3` ([14.5](../../../../docs/spec/14-standard-library/05-math.md)). The method is in [int/abs](../../int/abs/README.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-floors-apart](basic-floors-apart.kav) | basic | positive | abs of a difference |
| [conformance: math-abs-min-max-clamp-are-the-methods](../../../conformance/14-standard-library/math-abs-min-max-clamp-are-the-methods.kav) | basic | conformance | already a conformance test, linked, not copied |
| [forms-method](forms-method.kav) | forms | positive | math.abs(x) and the method x.abs() are two ways to write the same thing |
| n/a | layout |  | made by the tool from the other cases |
| [inputs-call-result](inputs-call-result.kav) | inputs | positive | abs of a call's result |
| [types-generic-floating.cases.toml](../types-generic-floating.cases.toml) | types | positive, 1 row | in a function generic over `Floating`, for `Float` and `Float32` |
| [nest-in-sum](nest-in-sum.kav) | nest | positive | abs inside a lambda of sum |
| [chain-is-even](chain-is-even.kav) | chain | positive | abs, then is_even |
| [places-module-constant.cases.toml](../places-module-constant.cases.toml) | places | positive, 1 row | in a module constant |
| [mix-for-loop.cases.toml](../mix-for-loop.cases.toml) | mix | positive, 1 row | in an `if` inside a `for` loop |
| [mix-match-guard.cases.toml](../mix-match-guard.cases.toml) | mix | positive, 1 row | the row `abs`: matched by arms with guards on the result |
| [mix-while-break.cases.toml](../mix-while-break.cases.toml) | mix | positive, 1 row | the row `abs`: in a `while` loop that ends with `break` |
| [mix-optional-field.cases.toml](../mix-optional-field.cases.toml) | mix | positive, 1 row | the row `abs`: on a record's `Float?` field, with `if let` and `??` |
| [mix-lambda-closure.cases.toml](../mix-lambda-closure.cases.toml) | mix | positive, 1 row | the row `abs`: in a lambda that keeps a copy of a local, given to `map` |
| [mix-record-method.cases.toml](../mix-record-method.cases.toml) | mix | positive, 1 row | the row `abs`: in a record's method, over a frozen list of records |
| [mix-named-defaults.cases.toml](../mix-named-defaults.cases.toml) | mix | positive, 1 row | the row `abs`: in a function with defaults, called with named arguments |
| [mix-dict-of-tuples.cases.toml](../mix-dict-of-tuples.cases.toml) | mix | positive, 1 row | the row `abs`: stored as a tuple in a dict, printed whole |
| [mix-union-payload.cases.toml](../mix-union-payload.cases.toml) | mix | positive, 1 row | the row `abs`: on a union variant's field, in a `match` arm |
| [mix-spawn-wait.cases.toml](../mix-spawn-wait.cases.toml) | mix | positive, 1 row | the row `abs`: in two spawned tasks, waited for in order |
| [mix-module-constant-example.cases.toml](../mix-module-constant-example.cases.toml) | mix | positive, 1 row | the row `abs`: in a function with an `example` that reads a module constant |
| [mix-for-continue-block.cases.toml](../mix-for-continue-block.cases.toml) | mix | positive, 1 row | the row `abs`: in a `for` loop with `continue`, inside a block whose last value is kept |
| [mix-int-match-guard.cases.toml](../mix-int-match-guard.cases.toml) | mix | positive, 1 row | the row `abs`: matched by literal arms and an arm with a guard |
| [mix-int-fail-catch.cases.toml](../mix-int-fail-catch.cases.toml) | mix | positive, 1 row | the row `abs`: in a `! Error` function that fails before a contract would break, caught with a fallback |
| [mix-int-spawn-wait.cases.toml](../mix-int-spawn-wait.cases.toml) | mix | positive, 1 row | the row `abs`: in two spawned tasks, waited for in order |
| [mix-int-module-constant-example.cases.toml](../mix-int-module-constant-example.cases.toml) | mix | positive, 1 row | the row `abs`: in a function with `require` and an `example` that reads a module constant |
| [mix-int-lambda-closure.cases.toml](../mix-int-lambda-closure.cases.toml) | mix | positive, 1 row | the row `abs`: in a lambda that keeps a copy of a local, given to `map` |
| [mix-int-while-break.cases.toml](../mix-int-while-break.cases.toml) | mix | positive, 1 row | the row `abs`: the test of an `if` in a `while` loop that ends with `break` |
| [mix-int-record-dict.cases.toml](../mix-int-record-dict.cases.toml) | mix | positive, 1 row | the row `abs`: in a record's method, its results stored in a dict |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 7 rows | near the smallest Int, zero, the largest UInt64, infinity, NaN, Float32, Decimal |
| [misuse-two-arguments](misuse-two-arguments.kav) | misuse | negative | two arguments |
| [fails.cases.toml](fails.cases.toml) | fails | failure, 3 rows | the smallest signed value |
| [conformance: math-abs-of-the-smallest-int8-panics](../../../conformance/14-standard-library/math-abs-of-the-smallest-int8-panics.kav) | fails | conformance | already a conformance test, linked, not copied |
| [recipes-largest-swing](recipes-largest-swing.kav) | recipes | positive | the largest change between two readings in a row, up or down, is found with math.abs |
| [recipes-hike-climb](recipes-hike-climb.kav) | recipes | positive | a hike's climb and descent |
| [recipes-parts-in-tolerance](recipes-parts-in-tolerance.kav) | recipes | positive | parts checked against their tolerance |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, 1 row | in a module constant and through parameters, the same value |
