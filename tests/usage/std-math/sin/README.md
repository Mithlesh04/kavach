# std.math.sin

`math.sin(x)` is the sine of an angle `x` in radians, for `Float` or `Float32`, in the same type: `math.sin(math.pi / 2.0)` is `1.0`. It is Kavach's own code, the same bits on every system, within one unit in the last place: `math.sin(1e22)` is `-0.8522008497671888` everywhere ([14.5](../../../../docs/spec/14-standard-library/05-math.md), [2.1](../../../../docs/spec/02-types/01-built-in-types.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-thirty-degrees](basic-thirty-degrees.kav) | basic | positive | sin of pi / 6 |
| n/a | forms | | one form, `math.sin(x)`: std.math has no method form of it |
| n/a | layout | | made by the tool from the other cases |
| [inputs-parameter](inputs-parameter.kav) | inputs | positive | the angle from a parameter |
| [types-generic-floating](types-generic-floating.kav) | types | positive | a generic T: Floating, Float and Float32 |
| [nest-in-sum](nest-in-sum.kav) | nest | positive | sin squared plus cos squared |
| [chain-abs](chain-abs.kav) | chain | positive | sin, then abs |
| [places-in-a-task](places-in-a-task.kav) | places | positive | sin in a spawned task |
| [mix-record-method](mix-record-method.kav) | mix | positive | sin in a record's method |
| [mix-match-guard.cases.toml](../mix-match-guard.cases.toml) | mix | positive, 1 row | the row `sin`: matched by arms with guards on the result |
| [mix-while-break.cases.toml](../mix-while-break.cases.toml) | mix | positive, 1 row | the row `sin`: in a `while` loop that ends with `break` |
| [mix-optional-field.cases.toml](../mix-optional-field.cases.toml) | mix | positive, 1 row | the row `sin`: on a record's `Float?` field, with `if let` and `??` |
| [mix-lambda-closure.cases.toml](../mix-lambda-closure.cases.toml) | mix | positive, 1 row | the row `sin`: in a lambda that keeps a copy of a local, given to `map` |
| [mix-record-method.cases.toml](../mix-record-method.cases.toml) | mix | positive, 1 row | the row `sin`: in a record's method, over a frozen list of records |
| [mix-named-defaults.cases.toml](../mix-named-defaults.cases.toml) | mix | positive, 1 row | the row `sin`: in a function with defaults, called with named arguments |
| [mix-dict-of-tuples.cases.toml](../mix-dict-of-tuples.cases.toml) | mix | positive, 1 row | the row `sin`: stored as a tuple in a dict, printed whole |
| [mix-union-payload.cases.toml](../mix-union-payload.cases.toml) | mix | positive, 1 row | the row `sin`: on a union variant's field, in a `match` arm |
| [mix-spawn-wait.cases.toml](../mix-spawn-wait.cases.toml) | mix | positive, 1 row | the row `sin`: in two spawned tasks, waited for in order |
| [mix-module-constant-example.cases.toml](../mix-module-constant-example.cases.toml) | mix | positive, 1 row | the row `sin`: in a function with an `example` that reads a module constant |
| [mix-for-continue-block.cases.toml](../mix-for-continue-block.cases.toml) | mix | positive, 1 row | the row `sin`: in a `for` loop with `continue`, inside a block whose last value is kept |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | zero, quarter and half turns, Float32 |
| [misuse-int-degrees](misuse-int-degrees.kav) | misuse | negative | an Int of degrees |
| n/a | fails | | gives a float for every float: out of its domain it is inf or NaN, never a panic (5.9) |
| [recipes-ramp-height](recipes-ramp-height.kav) | recipes | positive | how high a ramp rises |
| [recipes-throw-distance](recipes-throw-distance.kav) | recipes | positive | how far a ball is thrown at each angle |
| [recipes-tide-table](recipes-tide-table.kav) | recipes | positive | a tide table from a sine wave |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, 1 row | in a module constant and through parameters, the same value |
| [conformance: math-angles-exp-and-ln](../../../conformance/14-standard-library/math-angles-exp-and-ln.kav) | basic | conformance | already a conformance test, linked, not copied |
| [conformance: math-degrees-and-radians](../../../conformance/14-standard-library/math-degrees-and-radians.kav) | basic | conformance | already a conformance test, linked, not copied |
| [conformance: floats-give-the-same-bits-everywhere](../../../conformance/02-types/floats-give-the-same-bits-everywhere.kav) | basic | conformance | already a conformance test, linked, not copied |
