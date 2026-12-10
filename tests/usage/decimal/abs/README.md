# decimal.abs

`d.abs()` gives the absolute value of a plain `Decimal`, keeping its places. A `Decimal` has no size limit, so it never overflows ([14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md), [2.1](../../../../docs/spec/02-types/01-built-in-types.md)). `math.abs(d)` is the same ([14.5](../../../../docs/spec/14-standard-library/05-math.md)). A `Decimal<digits: d, places: p>` has it too, and it gives that type (2.1).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-refund](basic-refund.kav) | basic | positive | abs of -19.90 is 19.90 |
| [forms-math-function](forms-math-function.kav) | forms | positive | the method and `math.abs` |
| n/a | layout | | made by the tool from the other cases |
| [inputs-call-result](inputs-call-result.kav) | inputs | positive | on a call's result |
| [types-fixed-places](types-fixed-places.kav) | types | positive | on a `Decimal<digits: 10, places: 2>` |
| [nest-in-sum](nest-in-sum.kav) | nest | positive | inside a sum |
| [chain-then-round](chain-then-round.kav) | chain | positive | abs, then round |
| [places-module-constant](places-module-constant.kav) | places | positive | in a module constant |
| [mix-for-if](mix-for-if.kav) | mix | positive | counted in a `for` loop with an `if` |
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
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | zero with places, tiny and huge values |
| [misuse-into-float](misuse-into-float.kav) | misuse | negative | the result is a `Decimal` |
| n/a | fails | | a `Decimal` has no limit, so abs never panics |
| [recipes-largest-gap](recipes-largest-gap.kav) | recipes | positive | the largest gap between budget and spending |
| [recipes-reconcile-a-statement](recipes-reconcile-a-statement.kav) | recipes | positive | a statement reconciled entry by entry |
| [recipes-budget-check](recipes-budget-check.kav) | recipes | positive | spending over or under budget |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, a row of the group table | the same result from a known constant and from a parameter |
| [conformance: number-abs-on-every-number-type](../../../conformance/14-standard-library/number-abs-on-every-number-type.kav) | basic | conformance | already a conformance test, linked, not copied |
| [conformance: math-abs-min-max-clamp-are-the-methods](../../../conformance/14-standard-library/math-abs-min-max-clamp-are-the-methods.kav) | forms | conformance | already a conformance test, linked, not copied |
