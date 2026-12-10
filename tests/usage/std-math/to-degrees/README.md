# std.math.to_degrees

`math.to_degrees(x)` turns an angle in radians into degrees by one multiplication by `180 / pi`, rounded once, for `Float` or `Float32`, in the same type: `to_degrees(math.pi)` is `180.0` ([14.5](../../../../docs/spec/14-standard-library/05-math.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-half-turn](basic-half-turn.kav) | basic | positive | pi radians are 180.0 |
| n/a | forms | | one form, `math.to_degrees(x)`: std.math has no method form of it |
| n/a | layout | | made by the tool from the other cases |
| [inputs-call-result](inputs-call-result.kav) | inputs | positive | to_degrees of atan2's result |
| [types-generic-floating](types-generic-floating.kav) | types | positive | a generic T: Floating, Float and Float32 |
| [nest-in-sum](nest-in-sum.kav) | nest | positive | to_degrees inside a subtraction |
| [chain-clamp](chain-clamp.kav) | chain | positive | to_degrees, then clamp |
| [places-in-a-lambda](places-in-a-lambda.kav) | places | positive | to_degrees inside a lambda |
| [mix-list-max](mix-list-max.kav) | mix | positive | to_degrees of a list's optional max |
| [mix-match-guard.cases.toml](../mix-match-guard.cases.toml) | mix | positive, 1 row | the row `to-degrees`: matched by arms with guards on the result |
| [mix-while-break.cases.toml](../mix-while-break.cases.toml) | mix | positive, 1 row | the row `to-degrees`: in a `while` loop that ends with `break` |
| [mix-optional-field.cases.toml](../mix-optional-field.cases.toml) | mix | positive, 1 row | the row `to-degrees`: on a record's `Float?` field, with `if let` and `??` |
| [mix-lambda-closure.cases.toml](../mix-lambda-closure.cases.toml) | mix | positive, 1 row | the row `to-degrees`: in a lambda that keeps a copy of a local, given to `map` |
| [mix-record-method.cases.toml](../mix-record-method.cases.toml) | mix | positive, 1 row | the row `to-degrees`: in a record's method, over a frozen list of records |
| [mix-named-defaults.cases.toml](../mix-named-defaults.cases.toml) | mix | positive, 1 row | the row `to-degrees`: in a function with defaults, called with named arguments |
| [mix-dict-of-tuples.cases.toml](../mix-dict-of-tuples.cases.toml) | mix | positive, 1 row | the row `to-degrees`: stored as a tuple in a dict, printed whole |
| [mix-union-payload.cases.toml](../mix-union-payload.cases.toml) | mix | positive, 1 row | the row `to-degrees`: on a union variant's field, in a `match` arm |
| [mix-spawn-wait.cases.toml](../mix-spawn-wait.cases.toml) | mix | positive, 1 row | the row `to-degrees`: in two spawned tasks, waited for in order |
| [mix-module-constant-example.cases.toml](../mix-module-constant-example.cases.toml) | mix | positive, 1 row | the row `to-degrees`: in a function with an `example` that reads a module constant |
| [mix-for-continue-block.cases.toml](../mix-for-continue-block.cases.toml) | mix | positive, 1 row | the row `to-degrees`: in a `for` loop with `continue`, inside a block whose last value is kept |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 6 rows | zeros, a whole turn, infinity, NaN, Float32 |
| [misuse-without-use](misuse-without-use.kav) | misuse | negative | math without `use std.math` |
| n/a | fails | | gives a float for every float: out of its domain it is inf or NaN, never a panic (5.9) |
| [recipes-joint-angle](recipes-joint-angle.kav) | recipes | positive | a joint angle shown in degrees |
| [recipes-compass-direction](recipes-compass-direction.kav) | recipes | positive | a compass bearing from a direction |
| [recipes-ramp-slope](recipes-ramp-slope.kav) | recipes | positive | a ramp's slope in degrees |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, 1 row | in a module constant and through parameters, the same value |
| [conformance: math-degrees-and-radians](../../../conformance/14-standard-library/math-degrees-and-radians.kav) | basic | conformance | already a conformance test, linked, not copied |
