# decimal.max

`d.max(e)` gives the larger of two plain `Decimal`s; `math.max(d, e)` is the same ([14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md), [14.5](../../../../docs/spec/14-standard-library/05-math.md)). A literal argument takes the `Decimal` type from its place. A `Decimal<digits: d, places: p>` has it too, and it gives that type (2.1).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-higher-bid](basic-higher-bid.kav) | basic | positive | the higher of two bids |
| [forms-math-function](forms-math-function.kav) | forms | positive | the method and `math.max` |
| n/a | layout | | made by the tool from the other cases |
| [inputs-expression-argument](inputs-expression-argument.kav) | inputs | positive | an expression as the receiver, a literal as the argument |
| [types-fixed-places](types-fixed-places.kav) | types | positive | on a `Decimal<digits: 6, places: 2>` |
| [nest-in-product](nest-in-product.kav) | nest | positive | inside a product |
| [chain-then-min](chain-then-min.kav) | chain | positive | max, then min |
| [places-in-lambda](places-in-lambda.kav) | places | positive | inside a lambda given to `map` |
| [mix-if](mix-if.kav) | mix | positive | an `if` tests what max picked |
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
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | negatives, tiny and huge values, equal values |
| [misuse-mixed-places](misuse-mixed-places.kav) | misuse | negative | a `Decimal` with fixed places for a plain `Decimal` |
| n/a | fails | | max never panics |
| [recipes-minimum-charge](recipes-minimum-charge.kav) | recipes | positive | a delivery fee with a minimum charge |
| [recipes-sale-price-floor](recipes-sale-price-floor.kav) | recipes | positive | sale prices that never go below cost |
| [recipes-highest-balance](recipes-highest-balance.kav) | recipes | positive | the highest balance of a month |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, a row of the group table | the same result from a known constant and from a parameter |
| [conformance: math-abs-min-max-clamp-are-the-methods](../../../conformance/14-standard-library/math-abs-min-max-clamp-are-the-methods.kav) | forms | conformance | already a conformance test, linked, not copied |
