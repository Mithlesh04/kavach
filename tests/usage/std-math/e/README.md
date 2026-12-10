# std.math.e

`math.e` is Euler's number as a `Float` ([14.5](../../../../docs/spec/14-standard-library/05-math.md)). It is a value, not a function: it takes nothing.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-growth](basic-growth.kav) | basic | positive | e times an amount |
| [conformance: math-constants-are-full-precision-floats](../../../conformance/14-standard-library/math-constants-are-full-precision-floats.kav) | basic | conformance | already a conformance test, linked, not copied |
| [conformance: math-functions](../../../conformance/14-standard-library/math-functions.kav) | basic | conformance | already a conformance test, linked, not copied |
| n/a | forms |  | a constant, written one way |
| n/a | layout |  | made by the tool from the other cases |
| n/a | inputs |  | a constant takes no input |
| n/a | types |  | a `Float`; as a `Float32` in edges-as-float32 |
| [nest-in-ln](nest-in-ln.kav) | nest | positive | e inside ln |
| [chain-fract](chain-fract.kav) | chain | positive | e, then fract |
| [places-module-constant.cases.toml](../places-module-constant.cases.toml) | places | positive, 1 row | in a module constant |
| [mix-for-loop.cases.toml](../mix-for-loop.cases.toml) | mix | positive, 1 row | in an `if` inside a `for` loop |
| [mix-match-guard.cases.toml](../mix-match-guard.cases.toml) | mix | positive, 1 row | the row `e`: matched by arms with guards on the result |
| [mix-while-break.cases.toml](../mix-while-break.cases.toml) | mix | positive, 1 row | the row `e`: in a `while` loop that ends with `break` |
| [mix-optional-field.cases.toml](../mix-optional-field.cases.toml) | mix | positive, 1 row | the row `e`: on a record's `Float?` field, with `if let` and `??` |
| [mix-lambda-closure.cases.toml](../mix-lambda-closure.cases.toml) | mix | positive, 1 row | the row `e`: in a lambda that keeps a copy of a local, given to `map` |
| [mix-record-method.cases.toml](../mix-record-method.cases.toml) | mix | positive, 1 row | the row `e`: in a record's method, over a frozen list of records |
| [mix-named-defaults.cases.toml](../mix-named-defaults.cases.toml) | mix | positive, 1 row | the row `e`: in a function with defaults, called with named arguments |
| [mix-dict-of-tuples.cases.toml](../mix-dict-of-tuples.cases.toml) | mix | positive, 1 row | the row `e`: stored as a tuple in a dict, printed whole |
| [mix-union-payload.cases.toml](../mix-union-payload.cases.toml) | mix | positive, 1 row | the row `e`: on a union variant's field, in a `match` arm |
| [mix-spawn-wait.cases.toml](../mix-spawn-wait.cases.toml) | mix | positive, 1 row | the row `e`: in two spawned tasks, waited for in order |
| [mix-module-constant-example.cases.toml](../mix-module-constant-example.cases.toml) | mix | positive, 1 row | the row `e`: in a function with an `example` that reads a module constant |
| [mix-for-continue-block.cases.toml](../mix-for-continue-block.cases.toml) | mix | positive, 1 row | the row `e`: in a `for` loop with `continue`, inside a block whose last value is kept |
| [edges-as-float32](edges-as-float32.kav) | edges | positive | e as a Float32 |
| [misuse-assign](misuse-assign.kav) | misuse | negative | e can't be changed |
| n/a | fails |  | a constant can't fail |
| [recipes-continuous-interest](recipes-continuous-interest.kav) | recipes | positive | 1000 grown at 5% a year, added continuously, for 10 years is 1000 * e ** 0.5 |
| [recipes-tracer-decay](recipes-tracer-decay.kav) | recipes | positive | how much of a tracer is left |
| [recipes-compounding-limit](recipes-compounding-limit.kav) | recipes | positive | compounding that nears e |
| n/a | stages |  | a constant has no input to be known or not; in a module constant it is the same value (places) |
