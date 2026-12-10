# std.math.tan

`math.tan(x)` is the tangent of an angle `x` in radians, for `Float` or `Float32`, in the same type, within one unit in the last place, the same bits everywhere ([14.5](../../../../docs/spec/14-standard-library/05-math.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-forty-five-degrees](basic-forty-five-degrees.kav) | basic | positive | tan of pi / 4 |
| n/a | forms | | one form, `math.tan(x)`: std.math has no method form of it |
| n/a | layout | | made by the tool from the other cases |
| [inputs-call-result](inputs-call-result.kav) | inputs | positive | tan of to_radians' result |
| [types-generic-floating](types-generic-floating.kav) | types | positive | a generic T: Floating, Float and Float32 |
| [nest-in-quotient](nest-in-quotient.kav) | nest | positive | tan beside sin / cos |
| [chain-clamp](chain-clamp.kav) | chain | positive | tan, then clamp |
| [places-in-a-lambda](places-in-a-lambda.kav) | places | positive | tan inside a lambda |
| [mix-if](mix-if.kav) | mix | positive | tan in an if |
| [mix-match-guard.cases.toml](../mix-match-guard.cases.toml) | mix | positive, 1 row | the row `tan`: matched by arms with guards on the result |
| [mix-while-break.cases.toml](../mix-while-break.cases.toml) | mix | positive, 1 row | the row `tan`: in a `while` loop that ends with `break` |
| [mix-optional-field.cases.toml](../mix-optional-field.cases.toml) | mix | positive, 1 row | the row `tan`: on a record's `Float?` field, with `if let` and `??` |
| [mix-lambda-closure.cases.toml](../mix-lambda-closure.cases.toml) | mix | positive, 1 row | the row `tan`: in a lambda that keeps a copy of a local, given to `map` |
| [mix-record-method.cases.toml](../mix-record-method.cases.toml) | mix | positive, 1 row | the row `tan`: in a record's method, over a frozen list of records |
| [mix-named-defaults.cases.toml](../mix-named-defaults.cases.toml) | mix | positive, 1 row | the row `tan`: in a function with defaults, called with named arguments |
| [mix-dict-of-tuples.cases.toml](../mix-dict-of-tuples.cases.toml) | mix | positive, 1 row | the row `tan`: stored as a tuple in a dict, printed whole |
| [mix-union-payload.cases.toml](../mix-union-payload.cases.toml) | mix | positive, 1 row | the row `tan`: on a union variant's field, in a `match` arm |
| [mix-spawn-wait.cases.toml](../mix-spawn-wait.cases.toml) | mix | positive, 1 row | the row `tan`: in two spawned tasks, waited for in order |
| [mix-module-constant-example.cases.toml](../mix-module-constant-example.cases.toml) | mix | positive, 1 row | the row `tan`: in a function with an `example` that reads a module constant |
| [mix-for-continue-block.cases.toml](../mix-for-continue-block.cases.toml) | mix | positive, 1 row | the row `tan`: in a `for` loop with `continue`, inside a block whose last value is kept |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | zero, negative, a half turn, Float32 |
| [misuse-two-arguments](misuse-two-arguments.kav) | misuse | negative | two arguments |
| n/a | fails | | gives a float for every float: out of its domain it is inf or NaN, never a panic (5.9) |
| [recipes-road-grade](recipes-road-grade.kav) | recipes | positive | a road's grade in percent |
| [recipes-tree-height](recipes-tree-height.kav) | recipes | positive | a tree's height from an angle |
| [recipes-camera-coverage](recipes-camera-coverage.kav) | recipes | positive | how wide a scene a lens takes in |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, 1 row | in a module constant and through parameters, the same value |

No conformance test checks `tan` yet.
