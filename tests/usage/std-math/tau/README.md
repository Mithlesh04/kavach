# std.math.tau

`math.tau` is `2 * pi`, a whole turn in radians, as a `Float` ([14.5](../../../../docs/spec/14-standard-library/05-math.md)). It is a value, not a function: it takes nothing.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-quarter-of-a-turn](basic-quarter-of-a-turn.kav) | basic | positive | tau / 4 |
| n/a | forms | | a constant has one spelling |
| n/a | layout | | made by the tool from the other cases |
| n/a | inputs | | a constant takes no input |
| n/a | types | | a `Float` constant; as a `Float32` it is in edges |
| [nest-in-sin](nest-in-sin.kav) | nest | positive | tau inside sin |
| [chain-min](chain-min.kav) | chain | positive | tau, then min |
| [places-in-a-lambda](places-in-a-lambda.kav) | places | positive | tau inside a lambda |
| [mix-record-method](mix-record-method.kav) | mix | positive | tau in a record's method |
| [mix-match-guard.cases.toml](../mix-match-guard.cases.toml) | mix | positive, 1 row | the row `tau`: matched by arms with guards on the result |
| [mix-while-break.cases.toml](../mix-while-break.cases.toml) | mix | positive, 1 row | the row `tau`: in a `while` loop that ends with `break` |
| [mix-optional-field.cases.toml](../mix-optional-field.cases.toml) | mix | positive, 1 row | the row `tau`: on a record's `Float?` field, with `if let` and `??` |
| [mix-lambda-closure.cases.toml](../mix-lambda-closure.cases.toml) | mix | positive, 1 row | the row `tau`: in a lambda that keeps a copy of a local, given to `map` |
| [mix-record-method.cases.toml](../mix-record-method.cases.toml) | mix | positive, 1 row | the row `tau`: in a record's method, over a frozen list of records |
| [mix-named-defaults.cases.toml](../mix-named-defaults.cases.toml) | mix | positive, 1 row | the row `tau`: in a function with defaults, called with named arguments |
| [mix-dict-of-tuples.cases.toml](../mix-dict-of-tuples.cases.toml) | mix | positive, 1 row | the row `tau`: stored as a tuple in a dict, printed whole |
| [mix-union-payload.cases.toml](../mix-union-payload.cases.toml) | mix | positive, 1 row | the row `tau`: on a union variant's field, in a `match` arm |
| [mix-spawn-wait.cases.toml](../mix-spawn-wait.cases.toml) | mix | positive, 1 row | the row `tau`: in two spawned tasks, waited for in order |
| [mix-module-constant-example.cases.toml](../mix-module-constant-example.cases.toml) | mix | positive, 1 row | the row `tau`: in a function with an `example` that reads a module constant |
| [mix-for-continue-block.cases.toml](../mix-for-continue-block.cases.toml) | mix | positive, 1 row | the row `tau`: in a `for` loop with `continue`, inside a block whose last value is kept |
| [edges-as-float32](edges-as-float32.kav) | edges | positive | tau as a Float32 |
| [misuse-without-use](misuse-without-use.kav) | misuse | negative | math without `use std.math` |
| n/a | fails | | reading a constant can't fail |
| [recipes-wheel-distance](recipes-wheel-distance.kav) | recipes | positive | how far a wheel rolls in 100 turns |
| [recipes-rpm-to-radians](recipes-rpm-to-radians.kav) | recipes | positive | turns a minute as radians a second |
| [recipes-polygon-corners](recipes-polygon-corners.kav) | recipes | positive | the corners of a regular polygon |
| n/a | stages |  | a constant has no input to be known or not; in a module constant it is the same value (places) |
| [conformance: math-tau-inf-and-nan](../../../conformance/14-standard-library/math-tau-inf-and-nan.kav) | edges | conformance | already a conformance test, linked, not copied |
