# std.math.tanh

`math.tanh(x)` is the hyperbolic tangent, `sinh(x) / cosh(x)`, for `Float` or `Float32`, in the same type; it nears 1 and -1 far out ([14.5](../../../../docs/spec/14-standard-library/05-math.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-squash](basic-squash.kav) | basic | positive | tanh(0.5) as sinh / cosh |
| n/a | forms | | one form, `math.tanh(x)`: std.math has no method form of it |
| n/a | layout | | made by the tool from the other cases |
| [inputs-list-items](inputs-list-items.kav) | inputs | positive | each item of a list in a lambda |
| [types-generic-floating](types-generic-floating.kav) | types | positive | a generic T: Floating, Float and Float32 |
| [nest-in-atanh](nest-in-atanh.kav) | nest | positive | tanh inside atanh |
| [chain-abs](chain-abs.kav) | chain | positive | tanh, then abs |
| [places-module-constant](places-module-constant.kav) | places | positive | tanh in a module constant |
| [mix-for-tuples](mix-for-tuples.kav) | mix | positive | tanh after a for loop over tuples |
| [mix-match-guard.cases.toml](../mix-match-guard.cases.toml) | mix | positive, 1 row | the row `tanh`: matched by arms with guards on the result |
| [mix-while-break.cases.toml](../mix-while-break.cases.toml) | mix | positive, 1 row | the row `tanh`: in a `while` loop that ends with `break` |
| [mix-optional-field.cases.toml](../mix-optional-field.cases.toml) | mix | positive, 1 row | the row `tanh`: on a record's `Float?` field, with `if let` and `??` |
| [mix-lambda-closure.cases.toml](../mix-lambda-closure.cases.toml) | mix | positive, 1 row | the row `tanh`: in a lambda that keeps a copy of a local, given to `map` |
| [mix-record-method.cases.toml](../mix-record-method.cases.toml) | mix | positive, 1 row | the row `tanh`: in a record's method, over a frozen list of records |
| [mix-named-defaults.cases.toml](../mix-named-defaults.cases.toml) | mix | positive, 1 row | the row `tanh`: in a function with defaults, called with named arguments |
| [mix-dict-of-tuples.cases.toml](../mix-dict-of-tuples.cases.toml) | mix | positive, 1 row | the row `tanh`: stored as a tuple in a dict, printed whole |
| [mix-union-payload.cases.toml](../mix-union-payload.cases.toml) | mix | positive, 1 row | the row `tanh`: on a union variant's field, in a `match` arm |
| [mix-spawn-wait.cases.toml](../mix-spawn-wait.cases.toml) | mix | positive, 1 row | the row `tanh`: in two spawned tasks, waited for in order |
| [mix-module-constant-example.cases.toml](../mix-module-constant-example.cases.toml) | mix | positive, 1 row | the row `tanh`: in a function with an `example` that reads a module constant |
| [mix-for-continue-block.cases.toml](../mix-for-continue-block.cases.toml) | mix | positive, 1 row | the row `tanh`: in a `for` loop with `continue`, inside a block whose last value is kept |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | infinities, tiny, Float32 far out |
| [misuse-int-argument](misuse-int-argument.kav) | misuse | negative | an Int argument |
| n/a | fails | | gives a float for every float: out of its domain it is inf or NaN, never a panic (5.9) |
| [recipes-sentiment-meter](recipes-sentiment-meter.kav) | recipes | positive | a score shown as a percent |
| [recipes-neural-layer](recipes-neural-layer.kav) | recipes | positive | a tiny neural network layer |
| [recipes-soft-clipping](recipes-soft-clipping.kav) | recipes | positive | audio soft-clipped with tanh |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, 1 row | in a module constant and through parameters, the same value |
| [conformance: math-hyperbolic-functions](../../../conformance/14-standard-library/math-hyperbolic-functions.kav) | basic | conformance | already a conformance test, linked, not copied |
