# bigint.max

`b.max(c)` gives the larger of two `BigInt`s; `math.max(b, c)` is the same ([14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md), [14.5](../../../../docs/spec/14-standard-library/05-math.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-larger-total](basic-larger-total.kav) | basic | positive | the larger of two values past `Int` |
| [forms-math-function](forms-math-function.kav) | forms | positive | the method and `math.max` |
| n/a | layout | | made by the tool from the other cases |
| [inputs-expression-argument](inputs-expression-argument.kav) | inputs | positive | an expression as the argument |
| n/a | types | | takes and gives only `BigInt`; the other whole numbers are in [int](../../int/README.md) |
| [nest-in-list](nest-in-list.kav) | nest | positive | inside a list literal |
| [chain-then-min](chain-then-min.kav) | chain | positive | max, then min |
| [places-in-lambda](places-in-lambda.kav) | places | positive | inside a lambda given to `map` |
| [mix-if](mix-if.kav) | mix | positive | an `if` tells which value max picked |
| [mix-record-method.cases.toml](../mix-record-method.cases.toml) | mix | positive, 1 row | the row `max`: inside a record's method |
| [mix-dict-of-tuples.cases.toml](../mix-dict-of-tuples.cases.toml) | mix | positive, 1 row | the row `max`: in tuples kept in a dict, printed whole |
| [mix-lambda-closure.cases.toml](../mix-lambda-closure.cases.toml) | mix | positive, 1 row | the row `max`: in a lambda that closes over a local |
| [mix-spawn-wait.cases.toml](../mix-spawn-wait.cases.toml) | mix | positive, 1 row | the row `max`: in two spawned tasks, waited for in order |
| [mix-if-let.cases.toml](../mix-if-let.cases.toml) | mix | positive, 1 row | the row `max`: under an `if let` with an `else` |
| [mix-optional-chain.cases.toml](../mix-optional-chain.cases.toml) | mix | positive, 1 row | the row `max`: called through `?.`, with `??` for none |
| [mix-union-payload.cases.toml](../mix-union-payload.cases.toml) | mix | positive, 1 row | the row `max`: on a union variant's payload in a `match` |
| [mix-named-default.cases.toml](../mix-named-default.cases.toml) | mix | positive, 1 row | the row `max`: with default and named arguments |
| [mix-module-constant-example.cases.toml](../mix-module-constant-example.cases.toml) | mix | positive, 1 row | the row `max`: a module constant in an `example` |
| [mix-frozen-list.cases.toml](../mix-frozen-list.cases.toml) | mix | positive, 1 row | the row `max`: mapped over a frozen list |
| [mix-match-guard.cases.toml](../mix-match-guard.cases.toml) | mix | positive, 1 row | the row `max`: matched by arms with guards |
| [mix-while-break.cases.toml](../mix-while-break.cases.toml) | mix | positive, 1 row | the row `max`: the test of a `break` in a `while` loop |
| [mix-error-try.cases.toml](../mix-error-try.cases.toml) | mix | positive, 1 row | the row `max`: in a function that fails, called with `try`, caught in `main` |
| [mix-block-if.cases.toml](../mix-block-if.cases.toml) | mix | positive, 1 row | the row `max`: in a block's last value, then an `if` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 3 rows | equal values, one apart, a huge value |
| [misuse-float-argument](misuse-float-argument.kav) | misuse | negative | a `Float` argument |
| n/a | fails | | max never panics |
| [recipes-high-score](recipes-high-score.kav) | recipes | positive | the high score over all rounds |
| [recipes-auction-winner](recipes-auction-winner.kav) | recipes | positive | an auction's top bid and who placed it |
| [recipes-population-peak](recipes-population-peak.kav) | recipes | positive | a population's peak over the years |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, a row of the group table | the same result from a known constant and from a parameter |
| [conformance: bigint-has-abs-min-max-and-clamp](../../../conformance/02-types/bigint-has-abs-min-max-and-clamp.kav) | edges | conformance | already a conformance test, linked, not copied |
