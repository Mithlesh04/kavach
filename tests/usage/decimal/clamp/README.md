# decimal.clamp

`d.clamp(lo, hi)` gives a plain `Decimal` limited to `lo..=hi`; `math.clamp(d, lo, hi)` is the same. `lo` above `hi` breaks its contract: a panic ([14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md), [14.5](../../../../docs/spec/14-standard-library/05-math.md)). A `Decimal<digits: d, places: p>` has it too, and it gives that type (2.1).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-discount-rate](basic-discount-rate.kav) | basic | positive | a rate kept from 0 to 0.30 |
| [forms-math-function](forms-math-function.kav) | forms | positive | the method and `math.clamp` |
| n/a | layout | | made by the tool from the other cases |
| [inputs-call-bounds](inputs-call-bounds.kav) | inputs | positive | bounds from function calls |
| [types-fixed-places](types-fixed-places.kav) | types | positive | on a `Decimal<digits: 4, places: 2>` |
| [nest-in-product](nest-in-product.kav) | nest | positive | inside a product |
| [chain-then-round](chain-then-round.kav) | chain | positive | clamp, then round |
| [places-in-lambda](places-in-lambda.kav) | places | positive | inside a lambda given to `map` |
| [mix-record-sum](mix-record-sum.kav) | mix | positive | a record's field clamped inside a list's `sum` |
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
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | a negative bound, equal bounds, a huge value |
| [misuse-int-bound](misuse-int-bound.kav) | misuse | negative | an `Int` bound |
| [fails-low-above-high](fails-low-above-high.kav) | fails | failure | `lo` above `hi` panics |
| [recipes-progress](recipes-progress.kav) | recipes | positive | progress kept from 0 to 1 |
| [recipes-shipping-fee](recipes-shipping-fee.kav) | recipes | positive | a shipping fee kept within a range |
| [recipes-tip-from-input](recipes-tip-from-input.kav) | recipes | positive | a typed tip rate kept within 0 to 30 |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, a row of the group table | the same result from a known constant and from a parameter |
| [stages-known-bounds](stages-known-bounds.kav) | stages | negative | known bounds, low above high, are refused while compiling |
| [conformance: number-clamp-keeps-both-ends](../../../conformance/14-standard-library/number-clamp-keeps-both-ends.kav) | basic | conformance | already a conformance test, linked, not copied |
| [conformance: math-abs-min-max-clamp-are-the-methods](../../../conformance/14-standard-library/math-abs-min-max-clamp-are-the-methods.kav) | forms | conformance | already a conformance test, linked, not copied |
