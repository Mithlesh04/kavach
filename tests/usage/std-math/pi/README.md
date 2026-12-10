# std.math.pi

`math.pi` is the constant π as a `Float` ([14.5](../../../../docs/spec/14-standard-library/05-math.md)). It is a value, not a function: it takes nothing.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-quarter-turn](basic-quarter-turn.kav) | basic | positive | pi / 2 |
| n/a | forms | | a constant has one spelling |
| n/a | layout | | made by the tool from the other cases |
| n/a | inputs | | a constant takes no input |
| n/a | types | | a `Float` constant; as a `Float32` it is in edges |
| [nest-circle-area](nest-circle-area.kav) | nest | positive | pi inside a circle's area |
| [chain-fract](chain-fract.kav) | chain | positive | pi, then fract |
| [places-module-constant](places-module-constant.kav) | places | positive | pi in a module constant |
| [mix-record-method](mix-record-method.kav) | mix | positive | pi in a record's method |
| [mix-match-guard.cases.toml](../mix-match-guard.cases.toml) | mix | positive, 1 row | the row `pi`: matched by arms with guards on the result |
| [mix-while-break.cases.toml](../mix-while-break.cases.toml) | mix | positive, 1 row | the row `pi`: in a `while` loop that ends with `break` |
| [mix-optional-field.cases.toml](../mix-optional-field.cases.toml) | mix | positive, 1 row | the row `pi`: on a record's `Float?` field, with `if let` and `??` |
| [mix-lambda-closure.cases.toml](../mix-lambda-closure.cases.toml) | mix | positive, 1 row | the row `pi`: in a lambda that keeps a copy of a local, given to `map` |
| [mix-record-method.cases.toml](../mix-record-method.cases.toml) | mix | positive, 1 row | the row `pi`: in a record's method, over a frozen list of records |
| [mix-named-defaults.cases.toml](../mix-named-defaults.cases.toml) | mix | positive, 1 row | the row `pi`: in a function with defaults, called with named arguments |
| [mix-dict-of-tuples.cases.toml](../mix-dict-of-tuples.cases.toml) | mix | positive, 1 row | the row `pi`: stored as a tuple in a dict, printed whole |
| [mix-union-payload.cases.toml](../mix-union-payload.cases.toml) | mix | positive, 1 row | the row `pi`: on a union variant's field, in a `match` arm |
| [mix-spawn-wait.cases.toml](../mix-spawn-wait.cases.toml) | mix | positive, 1 row | the row `pi`: in two spawned tasks, waited for in order |
| [mix-module-constant-example.cases.toml](../mix-module-constant-example.cases.toml) | mix | positive, 1 row | the row `pi`: in a function with an `example` that reads a module constant |
| [mix-for-continue-block.cases.toml](../mix-for-continue-block.cases.toml) | mix | positive, 1 row | the row `pi`: in a `for` loop with `continue`, inside a block whose last value is kept |
| [edges-as-float32](edges-as-float32.kav) | edges | positive | pi as a Float32 |
| [misuse-float32-without-conversion](misuse-float32-without-conversion.kav) | misuse | negative | a Float given to a Float32 |
| n/a | fails | | reading a constant can't fail |
| [recipes-pizza-value](recipes-pizza-value.kav) | recipes | positive | which pizza costs less per square centimetre |
| [recipes-garden-beds](recipes-garden-beds.kav) | recipes | positive | the area of round garden beds |
| [recipes-can-sizes](recipes-can-sizes.kav) | recipes | positive | a can's volume and label |
| n/a | stages |  | a constant has no input to be known or not; in a module constant it is the same value (places) |
| [conformance: math-constants-are-full-precision-floats](../../../conformance/14-standard-library/math-constants-are-full-precision-floats.kav) | basic | conformance | already a conformance test, linked, not copied |
| [conformance: math-functions](../../../conformance/14-standard-library/math-functions.kav) | basic | conformance | already a conformance test, linked, not copied |
