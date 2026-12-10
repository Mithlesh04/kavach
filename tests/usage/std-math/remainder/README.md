# std.math.remainder

`math.remainder(x, y)` is IEEE's remainder, `x - n * y` with `n` the whole number nearest `x / y` (an even one at a tie), so it lies between `-y / 2` and `y / 2`; unlike `%`, which keeps `x`'s sign. For `Float` or `Float32`, in the same type ([14.5](../../../../docs/spec/14-standard-library/05-math.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-wrap-an-angle](basic-wrap-an-angle.kav) | basic | positive | 370 degrees back near 10 |
| n/a | forms | | one form, `math.remainder(x, y)`: std.math has no method form of it |
| n/a | layout | | made by the tool from the other cases |
| [inputs-parameters](inputs-parameters.kav) | inputs | positive | both from parameters |
| [types-generic-floating](types-generic-floating.kav) | types | positive | a generic T: Floating, Float and Float32 |
| [nest-in-abs-compare](nest-in-abs-compare.kav) | nest | positive | remainder inside a comparison |
| [chain-abs](chain-abs.kav) | chain | positive | remainder, then abs |
| [places-in-a-lambda](places-in-a-lambda.kav) | places | positive | remainder inside a lambda |
| [mix-sort-by](mix-sort-by.kav) | mix | positive | remainder in a sort_by key |
| [mix-match-guard.cases.toml](../mix-match-guard.cases.toml) | mix | positive, 1 row | the row `remainder`: matched by arms with guards on the result |
| [mix-while-break.cases.toml](../mix-while-break.cases.toml) | mix | positive, 1 row | the row `remainder`: in a `while` loop that ends with `break` |
| [mix-optional-field.cases.toml](../mix-optional-field.cases.toml) | mix | positive, 1 row | the row `remainder`: on a record's `Float?` field, with `if let` and `??` |
| [mix-lambda-closure.cases.toml](../mix-lambda-closure.cases.toml) | mix | positive, 1 row | the row `remainder`: in a lambda that keeps a copy of a local, given to `map` |
| [mix-record-method.cases.toml](../mix-record-method.cases.toml) | mix | positive, 1 row | the row `remainder`: in a record's method, over a frozen list of records |
| [mix-named-defaults.cases.toml](../mix-named-defaults.cases.toml) | mix | positive, 1 row | the row `remainder`: in a function with defaults, called with named arguments |
| [mix-dict-of-tuples.cases.toml](../mix-dict-of-tuples.cases.toml) | mix | positive, 1 row | the row `remainder`: stored as a tuple in a dict, printed whole |
| [mix-union-payload.cases.toml](../mix-union-payload.cases.toml) | mix | positive, 1 row | the row `remainder`: on a union variant's field, in a `match` arm |
| [mix-spawn-wait.cases.toml](../mix-spawn-wait.cases.toml) | mix | positive, 1 row | the row `remainder`: in two spawned tasks, waited for in order |
| [mix-module-constant-example.cases.toml](../mix-module-constant-example.cases.toml) | mix | positive, 1 row | the row `remainder`: in a function with an `example` that reads a module constant |
| [mix-for-continue-block.cases.toml](../mix-for-continue-block.cases.toml) | mix | positive, 1 row | the row `remainder`: in a `for` loop with `continue`, inside a block whose last value is kept |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 6 rows | ties both ways, a multiple, negative, small, Float32 |
| [misuse-int-divisor](misuse-int-divisor.kav) | misuse | negative | an Int divisor |
| n/a | fails | | gives a float for every float: out of its domain it is inf or NaN, never a panic (5.9) |
| [recipes-shortest-turn](recipes-shortest-turn.kav) | recipes | positive | the shortest turn between headings |
| [recipes-time-zone-gap](recipes-time-zone-gap.kav) | recipes | positive | the hours between two cities' clocks |
| [recipes-off-the-grid](recipes-off-the-grid.kav) | recipes | positive | how far a measurement is from a mark |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, 1 row | in a module constant and through parameters, the same value |
| [conformance: math-remainder-differs-from-percent](../../../conformance/14-standard-library/math-remainder-differs-from-percent.kav) | basic | conformance | already a conformance test, linked, not copied |
| [conformance: math-roots-logs-and-gamma](../../../conformance/14-standard-library/math-roots-logs-and-gamma.kav) | basic | conformance | already a conformance test, linked, not copied |
