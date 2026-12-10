# std.random.Key.shuffle

`key.shuffle<T>(items: [T]) -> [T]`: a copy of `items` in an order the key chooses, every order equally likely; `random.shuffle`'s Fisher–Yates shuffle, drawing from the key's words. Spec [14.15](../../../../docs/spec/14-standard-library/15-random.md#keys).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-repeatable-deal](basic-a-repeatable-deal.kav) | basic | positive | the same items, the same order again |
| [forms-named-argument](forms-named-argument.kav) | forms | positive | `items:` by name |
| n/a | layout | | made by the tool from other cases |
| [inputs-records-from-a-call](inputs-records-from-a-call.kav) | inputs | positive | records a call gives |
| [types-a-list-of-tuples](types-a-list-of-tuples.kav) | types | positive | tuples in, tuples out |
| [nest-inside-len](nest-inside-len.kav) | nest | positive | inside interpolation |
| [chain-the-first-two](chain-the-first-two.kav) | chain | positive | then a slice |
| [places-in-a-test-block](places-in-a-test-block.kav) | places | positive | in a `test` block |
| [mix-a-new-order-each-round](mix-a-new-order-each-round.kav) | mix | positive | a `for` loop with `fold` |
| [mix-with-other-features.matrix.toml](mix-with-other-features.matrix.toml) | mix | positive, 8 combinations | records sorted back, a `for` loop, `first()` with `??`, errors, `match` with a guard, a task, `all` with a lambda, a dict's keys |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 2 rows | one item, equal items |
| [misuse-text-for-a-list](misuse-text-for-a-list.kav) | misuse | negative | text is refused |
| n/a | fails | | the spec names no failure: every list can be shuffled |
| [recipes-a-tournament-draw](recipes-a-tournament-draw.kav) | recipes | positive | a tournament's first-round pairs |
| [recipes-deal-cards-to-players](recipes-deal-cards-to-players.kav) | recipes | positive | a shuffled deck dealt to four players |
| [recipes-question-order-for-each-student](recipes-question-order-for-each-student.kav) | recipes | positive | each student's questions in their own order |
| n/a | stages | | no contract to break, and the `Random` fake doesn't change keyed draws: every stage gives the same |

No items, and every order reachable: conformance [random-key-shuffle-is-a-permutation](../../../conformance/14-standard-library/random-key-shuffle-is-a-permutation.kav).
