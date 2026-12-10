# std.math.clamp

`math.clamp(x, lo, hi)` is the method `x.clamp(lo, hi)` (14.2) written as a function: `x` limited to `lo..=hi`, `NaN` when any of them is, and `lo` above `hi` breaks its contract, a panic. `math.clamp(15, 0, 10)` is `10` ([14.5](../../../../docs/spec/14-standard-library/05-math.md)). The method is in [int/clamp](../../int/clamp/README.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-volume](basic-volume.kav) | basic | positive | a volume kept from 0 to 10 |
| [conformance: math-abs-min-max-clamp-are-the-methods](../../../conformance/14-standard-library/math-abs-min-max-clamp-are-the-methods.kav) | basic | conformance | already a conformance test, linked, not copied |
| [forms-method](forms-method.kav) | forms | positive | math.clamp(x, lo, hi) and the method x.clamp(lo, hi) are two ways to write the same thing |
| [forms-named-arguments.cases.toml](../forms-named-arguments.cases.toml) | forms | positive, 1 row | named arguments |
| n/a | layout |  | made by the tool from the other cases |
| [inputs-named-limits](inputs-named-limits.kav) | inputs | positive | lo and hi by name |
| [types-generic-floating.cases.toml](../types-generic-floating.cases.toml) | types | positive, 1 row | in a function generic over `Floating`, for `Float` and `Float32` |
| [nest-in-product](nest-in-product.kav) | nest | positive | clamp inside a product |
| [chain-is-even](chain-is-even.kav) | chain | positive | clamp, then is_even |
| [places-module-constant.cases.toml](../places-module-constant.cases.toml) | places | positive, 1 row | in a module constant |
| [mix-for-loop.cases.toml](../mix-for-loop.cases.toml) | mix | positive, 1 row | in an `if` inside a `for` loop |
| [mix-match-guard.cases.toml](../mix-match-guard.cases.toml) | mix | positive, 1 row | the row `clamp`: matched by arms with guards on the result |
| [mix-while-break.cases.toml](../mix-while-break.cases.toml) | mix | positive, 1 row | the row `clamp`: in a `while` loop that ends with `break` |
| [mix-optional-field.cases.toml](../mix-optional-field.cases.toml) | mix | positive, 1 row | the row `clamp`: on a record's `Float?` field, with `if let` and `??` |
| [mix-lambda-closure.cases.toml](../mix-lambda-closure.cases.toml) | mix | positive, 1 row | the row `clamp`: in a lambda that keeps a copy of a local, given to `map` |
| [mix-record-method.cases.toml](../mix-record-method.cases.toml) | mix | positive, 1 row | the row `clamp`: in a record's method, over a frozen list of records |
| [mix-named-defaults.cases.toml](../mix-named-defaults.cases.toml) | mix | positive, 1 row | the row `clamp`: in a function with defaults, called with named arguments |
| [mix-dict-of-tuples.cases.toml](../mix-dict-of-tuples.cases.toml) | mix | positive, 1 row | the row `clamp`: stored as a tuple in a dict, printed whole |
| [mix-union-payload.cases.toml](../mix-union-payload.cases.toml) | mix | positive, 1 row | the row `clamp`: on a union variant's field, in a `match` arm |
| [mix-spawn-wait.cases.toml](../mix-spawn-wait.cases.toml) | mix | positive, 1 row | the row `clamp`: in two spawned tasks, waited for in order |
| [mix-module-constant-example.cases.toml](../mix-module-constant-example.cases.toml) | mix | positive, 1 row | the row `clamp`: in a function with an `example` that reads a module constant |
| [mix-for-continue-block.cases.toml](../mix-for-continue-block.cases.toml) | mix | positive, 1 row | the row `clamp`: in a `for` loop with `continue`, inside a block whose last value is kept |
| [mix-int-match-guard.cases.toml](../mix-int-match-guard.cases.toml) | mix | positive, 1 row | the row `clamp`: matched by literal arms and an arm with a guard |
| [mix-int-fail-catch.cases.toml](../mix-int-fail-catch.cases.toml) | mix | positive, 1 row | the row `clamp`: in a `! Error` function that fails before a contract would break, caught with a fallback |
| [mix-int-spawn-wait.cases.toml](../mix-int-spawn-wait.cases.toml) | mix | positive, 1 row | the row `clamp`: in two spawned tasks, waited for in order |
| [mix-int-module-constant-example.cases.toml](../mix-int-module-constant-example.cases.toml) | mix | positive, 1 row | the row `clamp`: in a function with `require` and an `example` that reads a module constant |
| [mix-int-lambda-closure.cases.toml](../mix-int-lambda-closure.cases.toml) | mix | positive, 1 row | the row `clamp`: in a lambda that keeps a copy of a local, given to `map` |
| [mix-int-while-break.cases.toml](../mix-int-while-break.cases.toml) | mix | positive, 1 row | the row `clamp`: the test of an `if` in a `while` loop that ends with `break` |
| [mix-int-record-dict.cases.toml](../mix-int-record-dict.cases.toml) | mix | positive, 1 row | the row `clamp`: in a record's method, its results stored in a dict |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 6 rows | at the limits, lo = hi, infinity, NaN, Float32 |
| [misuse-mixed-types](misuse-mixed-types.kav) | misuse | negative | an Int8 with Int limits |
| [fails-limits-swapped](fails-limits-swapped.kav) | fails | failure | lo above hi on floats |
| [conformance: math-clamp-with-lo-above-hi-panics](../../../conformance/14-standard-library/math-clamp-with-lo-above-hi-panics.kav) | fails | conformance | already a conformance test, linked, not copied |
| [recipes-slider-percent](recipes-slider-percent.kav) | recipes | positive | raw slider values are kept to a percentage from 0 to 100 |
| [recipes-brighten-pixels](recipes-brighten-pixels.kav) | recipes | positive | pixels brightened within 0 to 255 |
| [recipes-joystick-input](recipes-joystick-input.kav) | recipes | positive | joystick readings with a dead zone |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, 1 row | in a module constant and through parameters, the same value |
