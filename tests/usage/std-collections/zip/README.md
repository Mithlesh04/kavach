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
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | either list shorter, one pair, both empty |
| [misuse-one-list](misuse-one-list.kav) | misuse | negative | one list |
| n/a | fails | | it has no contract: any two lists give pairs |
| [recipes-a-receipt-from-two-columns](recipes-a-receipt-from-two-columns.kav) | recipes | positive | names and prices on a receipt |
| n/a | stages | | no contract: known and worked-out lists give the same pairs at every stage |
