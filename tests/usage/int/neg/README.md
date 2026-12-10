# int.neg

`x.neg()` is the method of the `Neg` interface that signed whole numbers meet as they are: the same as `-x`. For the smallest value of a signed type the result doesn't fit, so it panics ([2.16](../../../../docs/spec/02-types/16-operators.md), [5.6](../../../../docs/spec/05-errors.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-debt](basic-debt.kav) | basic | positive | 40 becomes -40 |
| [conformance: operators-in-generic-code](../../../conformance/02-types/operators-in-generic-code.kav) | basic | conformance | already a conformance test, linked, not copied |
| [forms-method-and-minus](forms-method-and-minus.kav) | forms | positive | `x.neg()` and `-x` |
| n/a | layout | | made by the tool from the other cases |
| [inputs-call-result](inputs-call-result.kav) | inputs | positive | on a call's result |
| [types.cases.toml](types.cases.toml) | types | positive, 5 rows | each signed type |
| [nest-in-product](nest-in-product.kav) | nest | positive | inside a product |
| [chain-then-max](chain-then-max.kav) | chain | positive | then `max` |
| [places-in-a-lambda](places-in-a-lambda.kav) | places | positive | inside `map`'s lambda |
| [mix-in-a-for-loop](mix-in-a-for-loop.kav) | mix | positive | added up in a `for` loop |
| [mix-match-guard.cases.toml](../mix-match-guard.cases.toml) | mix | positive, 1 row | the row `neg`: worked out in a `match`, with a guard on the sign |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | zero, each type's largest, one above the smallest |
| [misuse-argument](misuse-argument.kav) | misuse | negative | an argument given |
| [fails.cases.toml](fails.cases.toml) | fails | failure, 3 rows | the smallest value panics |
| [conformance: a-negated-smallest-int-of-bits-panics](../../../conformance/02-types/a-negated-smallest-int-of-bits-panics.kav) | fails | conformance | already a conformance test, linked, not copied |
| [recipes-undo-ledger](recipes-undo-ledger.kav) | recipes | positive | a ledger undone by opposite entries |
| [recipes-ledger-entries](recipes-ledger-entries.kav) | recipes | positive | credits and debits for a running balance |
| [recipes-retrace-a-path](recipes-retrace-a-path.kav) | recipes | positive | a path retraced with each step negated |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, 1 row | the row `neg`: a constant and a parameter give one result; a known value that always panics is a compile error: [stages-known-methods.cases.toml](../stages-known-methods.cases.toml) |
