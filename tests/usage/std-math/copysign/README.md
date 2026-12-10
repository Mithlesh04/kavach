# std.math.copysign

`math.copysign(x, y)` is `x`'s size with `y`'s sign, a zero's sign too, for `Float` or `Float32`, in the same type, exact: `copysign(3.0, -0.0)` is `-3.0` ([14.5](../../../../docs/spec/14-standard-library/05-math.md)). It is for the CPU only: a `gpu fn` that calls it is a compile error.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-debit](basic-debit.kav) | basic | positive | 2.5 with a minus sign |
| [conformance: math-trunc-sign-and-copysign](../../../conformance/14-standard-library/math-trunc-sign-and-copysign.kav) | basic | conformance | already a conformance test, linked, not copied |
| [forms-named-arguments.cases.toml](../forms-named-arguments.cases.toml) | forms | positive, 1 row | named arguments |
| n/a | layout |  | made by the tool from the other cases |
| [inputs-parameters](inputs-parameters.kav) | inputs | positive | size and sign from parameters |
| [types-generic-floating.cases.toml](../types-generic-floating.cases.toml) | types | positive, 1 row | in a function generic over `Floating`, for `Float` and `Float32` |
| [nest-in-sum](nest-in-sum.kav) | nest | positive | copysign inside a sum |
| [chain-abs](chain-abs.kav) | chain | positive | copysign, then abs |
| [places-module-constant.cases.toml](../places-module-constant.cases.toml) | places | positive, 1 row | in a module constant |
| [mix-for-loop.cases.toml](../mix-for-loop.cases.toml) | mix | positive, 1 row | in an `if` inside a `for` loop |
| [mix-match-guard.cases.toml](../mix-match-guard.cases.toml) | mix | positive, 1 row | the row `copysign`: matched by arms with guards on the result |
| [mix-while-break.cases.toml](../mix-while-break.cases.toml) | mix | positive, 1 row | the row `copysign`: in a `while` loop that ends with `break` |
| [mix-optional-field.cases.toml](../mix-optional-field.cases.toml) | mix | positive, 1 row | the row `copysign`: on a record's `Float?` field, with `if let` and `??` |
| [mix-lambda-closure.cases.toml](../mix-lambda-closure.cases.toml) | mix | positive, 1 row | the row `copysign`: in a lambda that keeps a copy of a local, given to `map` |
| [mix-record-method.cases.toml](../mix-record-method.cases.toml) | mix | positive, 1 row | the row `copysign`: in a record's method, over a frozen list of records |
| [mix-named-defaults.cases.toml](../mix-named-defaults.cases.toml) | mix | positive, 1 row | the row `copysign`: in a function with defaults, called with named arguments |
| [mix-dict-of-tuples.cases.toml](../mix-dict-of-tuples.cases.toml) | mix | positive, 1 row | the row `copysign`: stored as a tuple in a dict, printed whole |
| [mix-union-payload.cases.toml](../mix-union-payload.cases.toml) | mix | positive, 1 row | the row `copysign`: on a union variant's field, in a `match` arm |
| [mix-spawn-wait.cases.toml](../mix-spawn-wait.cases.toml) | mix | positive, 1 row | the row `copysign`: in two spawned tasks, waited for in order |
| [mix-module-constant-example.cases.toml](../mix-module-constant-example.cases.toml) | mix | positive, 1 row | the row `copysign`: in a function with an `example` that reads a module constant |
| [mix-for-continue-block.cases.toml](../mix-for-continue-block.cases.toml) | mix | positive, 1 row | the row `copysign`: in a `for` loop with `continue`, inside a block whose last value is kept |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | zeros, infinities, Float32 |
| [misuse-one-argument](misuse-one-argument.kav) | misuse | negative | the sign left out |
| n/a | fails |  | a float function never panics: past its domain it gives `NaN` or an infinity, in edges.cases.toml |
| [recipes-friction](recipes-friction.kav) | recipes | positive | friction slows a speed toward zero, either way, and stops it rather than turn it round |
| [recipes-audio-compressor](recipes-audio-compressor.kav) | recipes | positive | a compressor that keeps each sample's sign |
| [recipes-snap-toward-zero](recipes-snap-toward-zero.kav) | recipes | positive | values snapped toward zero, sign kept |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, 1 row | in a module constant and through parameters, the same value |
