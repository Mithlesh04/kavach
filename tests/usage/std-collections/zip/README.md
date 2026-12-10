# std.collections.zip

`collections.zip(a: [A], b: [B]) -> [(A, B)]`: pairs of the items at the same position, as long as the shorter list. Spec [14.9](../../../../docs/spec/14-standard-library/09-text-and-collections.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-names-and-scores](basic-names-and-scores.kav) | basic | positive | two lists of two |
| n/a | forms | | one way to write it: `collections.zip(a, b)` |
| n/a | layout | | made by the tool from other cases |
| [inputs-lists-from-calls](inputs-lists-from-calls.kav) | inputs | positive | a call's list, records |
| n/a | types | | generic over both item types: numbers, text and records are in other cases |
| [nest-in-a-for-loop](nest-in-a-for-loop.kav) | nest | positive | walked by `for` |
| [chain-then-slice](chain-then-slice.kav) | chain | positive | then a slice |
| [places-in-a-module-constant](places-in-a-module-constant.kav) | places | positive | a module constant |
| [mix-take-pairs-apart-in-the-for](mix-take-pairs-apart-in-the-for.kav) | mix | positive | a tuple pattern in `for`, a running total |
| [mix-optional-scores-in-a-match.cases.toml](mix-optional-scores-in-a-match.cases.toml) | mix | positive, 4 rows | optional items matched with `none` and a guard in a `for`, the pairs printed whole |
| [mix-records-a-dict-and-a-closure.cases.toml](mix-records-a-dict-and-a-closure.cases.toml) | mix | positive, 4 rows | records, a lambda over a local, a dict filled in a `for`, `get` with `??` |
| [mix-a-generic-weighted-sum-in-a-task.cases.toml](mix-a-generic-weighted-sum-in-a-task.cases.toml) | mix | positive, 5 rows | a generic function with a `Number` bound, a module constant, a spawned task |
| [mix-a-union-and-break](mix-a-union-and-break.kav) | mix | positive | union variants made in a lambda, `match` in a `for` with `break` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | either list shorter, one pair, both empty |
| [misuse-one-list](misuse-one-list.kav) | misuse | negative | one list |
| n/a | fails | | it has no contract: any two lists give pairs |
| [recipes-a-receipt-from-two-columns](recipes-a-receipt-from-two-columns.kav) | recipes | positive | names and prices on a receipt |
| [recipes-mark-a-test](recipes-mark-a-test.kav) | recipes | positive | answers marked against a key |
| [recipes-week-over-week](recipes-week-over-week.kav) | recipes | positive | this week's sales against last week's |
| n/a | stages | | no contract: known and worked-out lists give the same pairs at every stage |
