# float.clamp

`x.clamp(lo, hi)` gives `x` limited to `lo..=hi`, for a `Float` or `Float32`, and `NaN` when any of them is `NaN`. `lo` above `hi` breaks its contract: a panic ([14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md)). Whole numbers have their own `clamp` in [int/clamp](../../int/clamp/README.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-volume](basic-volume.kav) | basic | positive | a volume kept from 0.0 to 1.0 |
| [forms-function](forms-function.kav) | forms | positive | method and `math` function forms |
| n/a | layout | | made by the tool from the other cases |
| [inputs-variable-bounds](inputs-variable-bounds.kav) | inputs | positive | bounds from variables |
| [types-float32](types-float32.kav) | types | positive | on a `Float32` |
| [nest-in-subtraction](nest-in-subtraction.kav) | nest | positive | clamp inside a subtraction |
| [chain-then-abs](chain-then-abs.kav) | chain | positive | clamp, then abs |
| [places-lambda](places-lambda.kav) | places | positive | inside a lambda |
| [mix-record-field](mix-record-field.kav) | mix | positive | clamp keeps a record's field in range when a new record is made |
| [mix-record-method.cases.toml](../mix-record-method.cases.toml) | mix | positive, 1 row | the row `clamp`: inside a record's method |
| [mix-dict-of-tuples.cases.toml](../mix-dict-of-tuples.cases.toml) | mix | positive, 1 row | the row `clamp`: in tuples kept in a dict, printed whole |
| [mix-lambda-closure.cases.toml](../mix-lambda-closure.cases.toml) | mix | positive, 1 row | the row `clamp`: in a lambda that closes over a local |
| [mix-spawn-wait.cases.toml](../mix-spawn-wait.cases.toml) | mix | positive, 1 row | the row `clamp`: in two spawned tasks, waited for in order |
| [mix-if-let.cases.toml](../mix-if-let.cases.toml) | mix | positive, 1 row | the row `clamp`: under an `if let` with an `else` |
| [mix-optional-chain.cases.toml](../mix-optional-chain.cases.toml) | mix | positive, 1 row | the row `clamp`: called through `?.`, with `??` for none |
| [mix-union-payload.cases.toml](../mix-union-payload.cases.toml) | mix | positive, 1 row | the row `clamp`: on a union variant's payload in a `match` |
| [mix-named-default.cases.toml](../mix-named-default.cases.toml) | mix | positive, 1 row | the row `clamp`: with default and named arguments |
| [mix-module-constant-example.cases.toml](../mix-module-constant-example.cases.toml) | mix | positive, 1 row | the row `clamp`: a module constant in an `example` |
| [mix-frozen-list.cases.toml](../mix-frozen-list.cases.toml) | mix | positive, 1 row | the row `clamp`: mapped over a frozen list |
| [mix-match-guard.cases.toml](../mix-match-guard.cases.toml) | mix | positive, 1 row | the row `clamp`: matched by arms with guards |
| [mix-while-break.cases.toml](../mix-while-break.cases.toml) | mix | positive, 1 row | the row `clamp`: the test of a `break` in a `while` loop |
| [mix-error-try.cases.toml](../mix-error-try.cases.toml) | mix | positive, 1 row | the row `clamp`: in a function that fails, called with `try`, caught in `main` |
| [mix-block-if.cases.toml](../mix-block-if.cases.toml) | mix | positive, 1 row | the row `clamp`: in a block's last value, then an `if` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 8 rows | at each bound, equal bounds, infinities |
| [misuse-one-bound](misuse-one-bound.kav) | misuse | negative | one bound only |
| [fails-low-above-high](fails-low-above-high.kav) | fails | failure | `lo` above `hi` panics |
| [recipes-progress-percent](recipes-progress-percent.kav) | recipes | positive | a progress bar's percent stays from 0 to 100 even when more is done than planned |
| [recipes-thermostat](recipes-thermostat.kav) | recipes | positive | thermostat settings kept in range |
| [recipes-progress-bars](recipes-progress-bars.kav) | recipes | positive | progress bars that never overflow |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, 1 row (`clamp`) | the same result for a constant and for a parameter |
| [conformance: float-min-max-and-clamp](../../../conformance/14-standard-library/float-min-max-and-clamp.kav) | basic | conformance | already a conformance test, linked, not copied |
| [conformance: min-max-and-clamp-give-nan-for-nan](../../../conformance/14-standard-library/min-max-and-clamp-give-nan-for-nan.kav) | edges | conformance | already a conformance test, linked, not copied |
