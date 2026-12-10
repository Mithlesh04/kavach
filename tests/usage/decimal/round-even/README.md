# decimal.round_even

`d.round_even(places)` rounds a plain `Decimal` to `places` digits after the point, a half to the even digit, the accountants' rule. A `Decimal` with fewer places is given back as it is; `places` below 0 panics ([14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-tie-to-even](basic-tie-to-even.kav) | basic | positive | 1.005 to 2 places is 1.00 |
| [forms-named-places](forms-named-places.kav) | forms | positive | `places` passed by name |
| n/a | layout | | made by the tool from the other cases |
| [inputs-call-result](inputs-call-result.kav) | inputs | positive | on a call's result |
| n/a | types | | takes and gives a plain `Decimal`; a `Decimal<digits: d, places: p>`'s methods are not built (2.1) |
| [nest-in-list](nest-in-list.kav) | nest | positive | inside a list literal |
| [chain-then-max](chain-then-max.kav) | chain | positive | round_even, then max |
| [places-in-lambda](places-in-lambda.kav) | places | positive | inside a lambda given to `map` |
| [mix-if](mix-if.kav) | mix | positive | an `if` picks round_even or round |
| [mix-record-method.cases.toml](../mix-record-method.cases.toml) | mix | positive, 1 row | the row `round-even`: inside a record's method |
| [mix-dict-of-tuples.cases.toml](../mix-dict-of-tuples.cases.toml) | mix | positive, 1 row | the row `round-even`: in tuples kept in a dict, printed whole |
| [mix-lambda-closure.cases.toml](../mix-lambda-closure.cases.toml) | mix | positive, 1 row | the row `round-even`: in a lambda that closes over a local |
| [mix-spawn-wait.cases.toml](../mix-spawn-wait.cases.toml) | mix | positive, 1 row | the row `round-even`: in two spawned tasks, waited for in order |
| [mix-if-let.cases.toml](../mix-if-let.cases.toml) | mix | positive, 1 row | the row `round-even`: under an `if let` with an `else` |
| [mix-optional-chain.cases.toml](../mix-optional-chain.cases.toml) | mix | positive, 1 row | the row `round-even`: called through `?.`, with `??` for none |
| [mix-union-payload.cases.toml](../mix-union-payload.cases.toml) | mix | positive, 1 row | the row `round-even`: on a union variant's payload in a `match` |
| [mix-named-default.cases.toml](../mix-named-default.cases.toml) | mix | positive, 1 row | the row `round-even`: with default and named arguments |
| [mix-module-constant-example.cases.toml](../mix-module-constant-example.cases.toml) | mix | positive, 1 row | the row `round-even`: a module constant in an `example` |
| [mix-frozen-list.cases.toml](../mix-frozen-list.cases.toml) | mix | positive, 1 row | the row `round-even`: mapped over a frozen list |
| [mix-match-guard.cases.toml](../mix-match-guard.cases.toml) | mix | positive, 1 row | the row `round-even`: matched by arms with guards |
| [mix-while-break.cases.toml](../mix-while-break.cases.toml) | mix | positive, 1 row | the row `round-even`: the test of a `break` in a `while` loop |
| [mix-error-try.cases.toml](../mix-error-try.cases.toml) | mix | positive, 1 row | the row `round-even`: in a function that fails, called with `try`, caught in `main` |
| [mix-block-if.cases.toml](../mix-block-if.cases.toml) | mix | positive, 1 row | the row `round-even`: in a block's last value, then an `if` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 7 rows | odd and even ties, near a half, fewer places |
| [misuse-no-places](misuse-no-places.kav) | misuse | negative | places left out |
| [recipes-interest](recipes-interest.kav) | recipes | positive | interest per account by the bankers' rule, then the total |
| [recipes-fees-without-bias](recipes-fees-without-bias.kav) | recipes | positive | fees rounded with and without bias |
| [recipes-split-evenly](recipes-split-evenly.kav) | recipes | positive | a bill split evenly, the first share evening it out |
| [stages-known-negative-places](stages-known-negative-places.kav) | stages | negative | `places` of -1 written in the code always breaks the `require`: a compile error (7.7) |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, a row of the group table | the same result from a known constant and from a parameter |
| [conformance: floor-division-and-decimal-rounding](../../../conformance/14-standard-library/floor-division-and-decimal-rounding.kav) | basic | conformance | already a conformance test, linked, not copied |
| [conformance: decimal-round-even-on-negatives-and-ties](../../../conformance/14-standard-library/decimal-round-even-on-negatives-and-ties.kav) | edges | conformance | already a conformance test, linked, not copied |
| [conformance: decimal-round-even-to-negative-places-panics](../../../conformance/14-standard-library/decimal-round-even-to-negative-places-panics.kav) | fails | conformance | already a conformance test, linked, not copied |
