# std.uuid.Uuid.compare

`a < b`, `xs.sort()`: UUIDs are `Comparable` (2.16). Their order is that of their bits, as unsigned numbers, which is also the order of their text. Two are equal when their bits are. Spec [14.36](../../../../docs/spec/14-standard-library/36-uuid.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-older-before-newer](basic-older-before-newer.kav) | basic | positive | an earlier v7 is less |
| [forms.cases.toml](forms.cases.toml) | forms | positive, 6 rows | `<`, `<=`, `>`, `>=`, `==`, `!=` |
| n/a | layout | | made by the tool from other cases |
| n/a | inputs | | it compares two `Uuid`s, however they were made |
| n/a | types | | it takes only `Uuid`s ([misuse-compared-with-text](misuse-compared-with-text.kav)) |
| [nest-the-largest](nest-the-largest.kav) | nest | positive | `max` with a default |
| [chain-sort-then-display](chain-sort-then-display.kav) | chain | positive | `sort`, then their texts |
| n/a | places | | an operator works wherever an expression does: [recipes-the-page-after-the-last-id](recipes-the-page-after-the-last-id.kav) has it in a lambda |
| [mix-records-sorted-by-id](mix-records-sorted-by-id.kav) | mix | positive | `sort_by` on a record's id |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | nil and max, the top bit of `high` and `low`, ties |
| [misuse-compared-with-text](misuse-compared-with-text.kav) | misuse | negative | compared with a `String` |
| n/a | fails | | every two `Uuid`s compare |
| [recipes-the-page-after-the-last-id](recipes-the-page-after-the-last-id.kav) | recipes | positive | the next page after the last id seen |
| [recipes-merge-ids-of-two-shards](recipes-merge-ids-of-two-shards.kav) | recipes | positive | sorted ids of two shards merged |
| [recipes-events-in-the-order-they-happened](recipes-events-in-the-order-they-happened.kav) | recipes | positive | events put in order by their v7 ids |
| n/a | stages | | it compares bits while running; no stage changes it |

v7 UUIDs sorted by time, as `Uuid`s and as text: conformance [uuid-v7-sorts-by-time](../../../conformance/14-standard-library/uuid-v7-sorts-by-time.kav).
