# bigint.abs

`b.abs()` gives the absolute value of a `BigInt`; `math.abs(b)` is the same. A `BigInt` has no smallest value, so unlike `Int`'s, its `abs` never overflows: `abs` of the smallest `Int`, as a `BigInt`, is one past the largest `Int` ([14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md), [14.5](../../../../docs/spec/14-standard-library/05-math.md), [2.1](../../../../docs/spec/02-types/01-built-in-types.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-large-debt](basic-large-debt.kav) | basic | positive | abs of a value too large for `Int` |
| [forms-math-function](forms-math-function.kav) | forms | positive | the method and `math.abs` |
| n/a | layout | | made by the tool from the other cases |
| [inputs-call-result](inputs-call-result.kav) | inputs | positive | on a call's result |
| n/a | types | | takes and gives only `BigInt`; the other whole numbers are in [int](../../int/README.md) |
| [nest-in-sum](nest-in-sum.kav) | nest | positive | inside a sum |
| [chain-then-min](chain-then-min.kav) | chain | positive | abs, then min |
| [places-in-lambda](places-in-lambda.kav) | places | positive | inside a lambda given to `map` |
| [mix-for-loop](mix-for-loop.kav) | mix | positive | sizes added up in a `for` loop |
| [mix-record-method.cases.toml](../mix-record-method.cases.toml) | mix | positive, 1 row | the row `abs`: inside a record's method |
| [mix-dict-of-tuples.cases.toml](../mix-dict-of-tuples.cases.toml) | mix | positive, 1 row | the row `abs`: in tuples kept in a dict, printed whole |
| [mix-lambda-closure.cases.toml](../mix-lambda-closure.cases.toml) | mix | positive, 1 row | the row `abs`: in a lambda that closes over a local |
| [mix-spawn-wait.cases.toml](../mix-spawn-wait.cases.toml) | mix | positive, 1 row | the row `abs`: in two spawned tasks, waited for in order |
| [mix-if-let.cases.toml](../mix-if-let.cases.toml) | mix | positive, 1 row | the row `abs`: under an `if let` with an `else` |
| [mix-optional-chain.cases.toml](../mix-optional-chain.cases.toml) | mix | positive, 1 row | the row `abs`: called through `?.`, with `??` for none |
| [mix-union-payload.cases.toml](../mix-union-payload.cases.toml) | mix | positive, 1 row | the row `abs`: on a union variant's payload in a `match` |
| [mix-named-default.cases.toml](../mix-named-default.cases.toml) | mix | positive, 1 row | the row `abs`: with default and named arguments |
| [mix-module-constant-example.cases.toml](../mix-module-constant-example.cases.toml) | mix | positive, 1 row | the row `abs`: a module constant in an `example` |
| [mix-frozen-list.cases.toml](../mix-frozen-list.cases.toml) | mix | positive, 1 row | the row `abs`: mapped over a frozen list |
| [mix-match-guard.cases.toml](../mix-match-guard.cases.toml) | mix | positive, 1 row | the row `abs`: matched by arms with guards |
| [mix-while-break.cases.toml](../mix-while-break.cases.toml) | mix | positive, 1 row | the row `abs`: the test of a `break` in a `while` loop |
| [mix-error-try.cases.toml](../mix-error-try.cases.toml) | mix | positive, 1 row | the row `abs`: in a function that fails, called with `try`, caught in `main` |
| [mix-block-if.cases.toml](../mix-block-if.cases.toml) | mix | positive, 1 row | the row `abs`: in a block's last value, then an `if` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | zero, -1, the smallest `Int`, past `UInt64` |
| [misuse-into-int](misuse-into-int.kav) | misuse | negative | the result is a `BigInt` |
| n/a | fails | | a `BigInt` has no limit, so abs never panics |
| [recipes-ledger-gap](recipes-ledger-gap.kav) | recipes | positive | the gap between two ledger totals |
| [recipes-counter-drift](recipes-counter-drift.kav) | recipes | positive | counters drifting either way from a reference |
| [recipes-net-and-gross](recipes-net-and-gross.kav) | recipes | positive | net and gross of huge transfers |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, a row of the group table | the same result from a known constant and from a parameter |
| [conformance: bigint-has-abs-min-max-and-clamp](../../../conformance/02-types/bigint-has-abs-min-max-and-clamp.kav) | edges | conformance | already a conformance test, linked, not copied |
