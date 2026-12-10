# std.math.cos

`math.cos(x)` is the cosine of an angle `x` in radians, for `Float` or `Float32`, in the same type, within one unit in the last place, the same bits everywhere ([14.5](../../../../docs/spec/14-standard-library/05-math.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-sixty-degrees](basic-sixty-degrees.kav) | basic | positive | cos of pi / 3 |
| [conformance: math-angles-exp-and-ln](../../../conformance/14-standard-library/math-angles-exp-and-ln.kav) | basic | conformance | already a conformance test, linked, not copied |
| n/a | forms |  | one argument, written one way; only `abs`, `min`, `max` and `clamp` have a method form too |
| n/a | layout |  | made by the tool from the other cases |
| [inputs-parameter](inputs-parameter.kav) | inputs | positive | the angle from a parameter |
| [types-generic-floating.cases.toml](../types-generic-floating.cases.toml) | types | positive, 1 row | in a function generic over `Floating`, for `Float` and `Float32` |
| [nest-in-point](nest-in-point.kav) | nest | positive | cos inside a tuple |
| [chain-max](chain-max.kav) | chain | positive | cos, then max |
| [places-module-constant.cases.toml](../places-module-constant.cases.toml) | places | positive, 1 row | in a module constant |
| [mix-for-loop.cases.toml](../mix-for-loop.cases.toml) | mix | positive, 1 row | in an `if` inside a `for` loop |
| [mix-match-guard.cases.toml](../mix-match-guard.cases.toml) | mix | positive, 1 row | the row `cos`: matched by arms with guards on the result |
| [mix-while-break.cases.toml](../mix-while-break.cases.toml) | mix | positive, 1 row | the row `cos`: in a `while` loop that ends with `break` |
| [mix-optional-field.cases.toml](../mix-optional-field.cases.toml) | mix | positive, 1 row | the row `cos`: on a record's `Float?` field, with `if let` and `??` |
| [mix-lambda-closure.cases.toml](../mix-lambda-closure.cases.toml) | mix | positive, 1 row | the row `cos`: in a lambda that keeps a copy of a local, given to `map` |
| [mix-record-method.cases.toml](../mix-record-method.cases.toml) | mix | positive, 1 row | the row `cos`: in a record's method, over a frozen list of records |
| [mix-named-defaults.cases.toml](../mix-named-defaults.cases.toml) | mix | positive, 1 row | the row `cos`: in a function with defaults, called with named arguments |
| [mix-dict-of-tuples.cases.toml](../mix-dict-of-tuples.cases.toml) | mix | positive, 1 row | the row `cos`: stored as a tuple in a dict, printed whole |
| [mix-union-payload.cases.toml](../mix-union-payload.cases.toml) | mix | positive, 1 row | the row `cos`: on a union variant's field, in a `match` arm |
| [mix-spawn-wait.cases.toml](../mix-spawn-wait.cases.toml) | mix | positive, 1 row | the row `cos`: in two spawned tasks, waited for in order |
| [mix-module-constant-example.cases.toml](../mix-module-constant-example.cases.toml) | mix | positive, 1 row | the row `cos`: in a function with an `example` that reads a module constant |
| [mix-for-continue-block.cases.toml](../mix-for-continue-block.cases.toml) | mix | positive, 1 row | the row `cos`: in a `for` loop with `continue`, inside a block whose last value is kept |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 7 rows | zeros, turns, a negative angle, Float32 |
| [misuse-without-use](misuse-without-use.kav) | misuse | negative | math without `use std.math` |
| n/a | fails |  | a float function never panics: past its domain it gives `NaN` or an infinity, in edges.cases.toml |
| [recipes-ladder-base](recipes-ladder-base.kav) | recipes | positive | how far from the wall a 10 m ladder stands at each angle, to the centimetre |
| [recipes-work-on-a-cart](recipes-work-on-a-cart.kav) | recipes | positive | the work a push does |
| [recipes-clock-hand](recipes-clock-hand.kav) | recipes | positive | the tip of a clock's minute hand |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, 1 row | in a module constant and through parameters, the same value |
