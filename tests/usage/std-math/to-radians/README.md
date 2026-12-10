# std.math.to_radians

`math.to_radians(x)` turns an angle in degrees into radians by one multiplication by `pi / 180`, rounded once, for `Float` or `Float32`, in the same type ([14.5](../../../../docs/spec/14-standard-library/05-math.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-right-angle](basic-right-angle.kav) | basic | positive | 90 degrees near pi / 2 |
| n/a | forms | | one form, `math.to_radians(x)`: std.math has no method form of it |
| n/a | layout | | made by the tool from the other cases |
| [inputs-call-result](inputs-call-result.kav) | inputs | positive | to_radians of a call's result |
| [types-generic-floating](types-generic-floating.kav) | types | positive | a generic T: Floating, Float and Float32 |
| [nest-in-cos](nest-in-cos.kav) | nest | positive | to_radians inside cos |
| [chain-to-degrees](chain-to-degrees.kav) | chain | positive | there and back |
| [places-module-constant](places-module-constant.kav) | places | positive | to_radians in a module constant |
| [mix-for-loop](mix-for-loop.kav) | mix | positive | to_radians in a for loop |
| [mix-match-guard.cases.toml](../mix-match-guard.cases.toml) | mix | positive, 1 row | the row `to-radians`: matched by arms with guards on the result |
| [mix-while-break.cases.toml](../mix-while-break.cases.toml) | mix | positive, 1 row | the row `to-radians`: in a `while` loop that ends with `break` |
| [mix-optional-field.cases.toml](../mix-optional-field.cases.toml) | mix | positive, 1 row | the row `to-radians`: on a record's `Float?` field, with `if let` and `??` |
| [mix-lambda-closure.cases.toml](../mix-lambda-closure.cases.toml) | mix | positive, 1 row | the row `to-radians`: in a lambda that keeps a copy of a local, given to `map` |
| [mix-record-method.cases.toml](../mix-record-method.cases.toml) | mix | positive, 1 row | the row `to-radians`: in a record's method, over a frozen list of records |
| [mix-named-defaults.cases.toml](../mix-named-defaults.cases.toml) | mix | positive, 1 row | the row `to-radians`: in a function with defaults, called with named arguments |
| [mix-dict-of-tuples.cases.toml](../mix-dict-of-tuples.cases.toml) | mix | positive, 1 row | the row `to-radians`: stored as a tuple in a dict, printed whole |
| [mix-union-payload.cases.toml](../mix-union-payload.cases.toml) | mix | positive, 1 row | the row `to-radians`: on a union variant's field, in a `match` arm |
| [mix-spawn-wait.cases.toml](../mix-spawn-wait.cases.toml) | mix | positive, 1 row | the row `to-radians`: in two spawned tasks, waited for in order |
| [mix-module-constant-example.cases.toml](../mix-module-constant-example.cases.toml) | mix | positive, 1 row | the row `to-radians`: in a function with an `example` that reads a module constant |
| [mix-for-continue-block.cases.toml](../mix-for-continue-block.cases.toml) | mix | positive, 1 row | the row `to-radians`: in a `for` loop with `continue`, inside a block whose last value is kept |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 7 rows | zeros, a negative and a whole turn, infinity, NaN, Float32 |
| [misuse-int-argument](misuse-int-argument.kav) | misuse | negative | whole degrees as an Int |
| n/a | fails | | gives a float for every float: out of its domain it is inf or NaN, never a panic (5.9) |
| [recipes-point-on-a-circle](recipes-point-on-a-circle.kav) | recipes | positive | a point at 30 degrees |
| [recipes-flight-distance](recipes-flight-distance.kav) | recipes | positive | the distance between cities |
| [recipes-curve-length](recipes-curve-length.kav) | recipes | positive | the length of a road curve |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, 1 row | in a module constant and through parameters, the same value |
| [conformance: math-degrees-and-radians](../../../conformance/14-standard-library/math-degrees-and-radians.kav) | basic | conformance | already a conformance test, linked, not copied |
