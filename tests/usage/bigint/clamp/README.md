# bigint.clamp

`b.clamp(lo, hi)` gives a `BigInt` limited to `lo..=hi`; `math.clamp(b, lo, hi)` is the same. `lo` above `hi` breaks its contract: a panic ([14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md), [14.5](../../../../docs/spec/14-standard-library/05-math.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-cap-a-total](basic-cap-a-total.kav) | basic | positive | a huge total capped at the largest `UInt64` |
| [forms-math-function](forms-math-function.kav) | forms | positive | the method and `math.clamp` |
| n/a | layout | | made by the tool from the other cases |
| [inputs-variable-bounds](inputs-variable-bounds.kav) | inputs | positive | bounds from variables |
| n/a | types | | takes and gives only `BigInt`; the other whole numbers are in [int](../../int/README.md) |
| [nest-in-conversion](nest-in-conversion.kav) | nest | positive | inside `Int(…)`, so the conversion can't panic |
| [chain-then-abs](chain-then-abs.kav) | chain | positive | clamp, then abs |
| [places-in-lambda](places-in-lambda.kav) | places | positive | inside a lambda given to `map` |
| [mix-for-loop](mix-for-loop.kav) | mix | positive | deposits clamped and added in a `for` loop |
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
| [edges.cases.toml](edges.cases.toml) | edges | positive, 3 rows | equal bounds, at the high bound, inside |
| [misuse-int-bound](misuse-int-bound.kav) | misuse | negative | an `Int` bound |
| [fails-low-above-high](fails-low-above-high.kav) | fails | failure | `lo` above `hi` panics |
| [recipes-store-as-counter](recipes-store-as-counter.kav) | recipes | positive | a total clamped into `UInt64` before it is stored |
| [recipes-capped-growth](recipes-capped-growth.kav) | recipes | positive | points that grow up to a cap |
| [recipes-tax-brackets](recipes-tax-brackets.kav) | recipes | positive | tax worked out bracket by bracket |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, a row of the group table | the same result from a known constant and from a parameter |
| [stages-known-bounds](stages-known-bounds.kav) | stages | negative | known bounds, low above high, are refused while compiling |
| [conformance: bigint-has-abs-min-max-and-clamp](../../../conformance/02-types/bigint-has-abs-min-max-and-clamp.kav) | edges | conformance | already a conformance test, linked, not copied |
| [conformance: clamp-with-lo-above-hi-panics](../../../conformance/14-standard-library/clamp-with-lo-above-hi-panics.kav) | fails | conformance | already a conformance test, linked, not copied |
