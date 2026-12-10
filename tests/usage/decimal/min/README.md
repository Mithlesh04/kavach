# decimal.min

`d.min(e)` gives the smaller of two plain `Decimal`s; `math.min(d, e)` is the same ([14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md), [14.5](../../../../docs/spec/14-standard-library/05-math.md)). A literal argument takes the `Decimal` type from its place. A `Decimal<digits: d, places: p>` has it too, and it gives that type (2.1).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-cheaper-quote](basic-cheaper-quote.kav) | basic | positive | the cheaper of two quotes |
| [forms-math-function](forms-math-function.kav) | forms | positive | the method and `math.min` |
| n/a | layout | | made by the tool from the other cases |
| [inputs-call-argument](inputs-call-argument.kav) | inputs | positive | a call's result as the argument |
| [types-fixed-places](types-fixed-places.kav) | types | positive | on a `Decimal<digits: 6, places: 2>` |
| [nest-in-subtraction](nest-in-subtraction.kav) | nest | positive | a capped discount taken off a price |
| [chain-then-round](chain-then-round.kav) | chain | positive | min, then round |
| [places-in-lambda](places-in-lambda.kav) | places | positive | inside a lambda given to `map` |
| [mix-for-loop](mix-for-loop.kav) | mix | positive | the cheapest quote in a `for` loop over a slice |
| [mix-record-method.cases.toml](../mix-record-method.cases.toml) | mix | positive, 1 row | the row `min`: inside a record's method |
| [mix-dict-of-tuples.cases.toml](../mix-dict-of-tuples.cases.toml) | mix | positive, 1 row | the row `min`: in tuples kept in a dict, printed whole |
| [mix-lambda-closure.cases.toml](../mix-lambda-closure.cases.toml) | mix | positive, 1 row | the row `min`: in a lambda that closes over a local |
| [mix-spawn-wait.cases.toml](../mix-spawn-wait.cases.toml) | mix | positive, 1 row | the row `min`: in two spawned tasks, waited for in order |
| [mix-if-let.cases.toml](../mix-if-let.cases.toml) | mix | positive, 1 row | the row `min`: under an `if let` with an `else` |
| [mix-optional-chain.cases.toml](../mix-optional-chain.cases.toml) | mix | positive, 1 row | the row `min`: called through `?.`, with `??` for none |
| [mix-union-payload.cases.toml](../mix-union-payload.cases.toml) | mix | positive, 1 row | the row `min`: on a union variant's payload in a `match` |
| [mix-named-default.cases.toml](../mix-named-default.cases.toml) | mix | positive, 1 row | the row `min`: with default and named arguments |
| [mix-module-constant-example.cases.toml](../mix-module-constant-example.cases.toml) | mix | positive, 1 row | the row `min`: a module constant in an `example` |
| [mix-frozen-list.cases.toml](../mix-frozen-list.cases.toml) | mix | positive, 1 row | the row `min`: mapped over a frozen list |
| [mix-match-guard.cases.toml](../mix-match-guard.cases.toml) | mix | positive, 1 row | the row `min`: matched by arms with guards |
| [mix-while-break.cases.toml](../mix-while-break.cases.toml) | mix | positive, 1 row | the row `min`: the test of a `break` in a `while` loop |
| [mix-error-try.cases.toml](../mix-error-try.cases.toml) | mix | positive, 1 row | the row `min`: in a function that fails, called with `try`, caught in `main` |
| [mix-block-if.cases.toml](../mix-block-if.cases.toml) | mix | positive, 1 row | the row `min`: in a block's last value, then an `if` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | negatives, tiny and huge values, equal values |
| [misuse-float-argument](misuse-float-argument.kav) | misuse | negative | a `Float` argument |
| n/a | fails | | min never panics |
| [recipes-cap-a-refund](recipes-cap-a-refund.kav) | recipes | positive | a refund never more than what was paid |
| [recipes-insurance-cover](recipes-insurance-cover.kav) | recipes | positive | claims paid up to the cover left |
| [recipes-cheapest-supplier](recipes-cheapest-supplier.kav) | recipes | positive | the cheapest quote per part |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, a row of the group table | the same result from a known constant and from a parameter |
| [conformance: math-abs-min-max-clamp-are-the-methods](../../../conformance/14-standard-library/math-abs-min-max-clamp-are-the-methods.kav) | forms | conformance | already a conformance test, linked, not copied |
