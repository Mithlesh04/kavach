# std.random.shuffle

`random.shuffle<T>(items: [T]) -> [T] uses Random`: a copy of `items` in a random order, every order equally likely. Spec [14.15](../../../../docs/spec/14-standard-library/15-random.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-same-cards-new-order](basic-same-cards-new-order.kav) | basic | positive | the same items; the list is unchanged |
| [forms-named-argument](forms-named-argument.kav) | forms | positive | `items:` by name |
| n/a | layout | | made by the tool from other cases |
| [inputs-a-range-and-records](inputs-a-range-and-records.kav) | inputs | positive | a mapped range, records |
| [types-a-list-of-chars](types-a-list-of-chars.kav) | types | positive | `[Char]` in, `[Char]` out |
| [nest-inside-len](nest-inside-len.kav) | nest | positive | inside interpolation |
| [chain-take-the-first-two](chain-take-the-first-two.kav) | chain | positive | then a slice |
| [places-in-a-test-block](places-in-a-test-block.kav) | places | positive | in a `test` block, with the `Random` fake |
| [mix-seats-in-a-for-loop](mix-seats-in-a-for-loop.kav) | mix | positive | a `for` loop with `enumerate` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 3 rows | no items, one, equal items |
| [misuse-a-public-function-without-random](misuse-a-public-function-without-random.kav) | misuse | negative | `uses Random` left out of a `pub fn` |
| n/a | fails | | the spec names no failure: every list can be shuffled |
| [recipes-a-quiz-in-a-new-order](recipes-a-quiz-in-a-new-order.kav) | recipes | positive | quiz questions in a new order |
| [recipes-seat-guests-at-tables](recipes-seat-guests-at-tables.kav) | recipes | positive | guests seated at tables of two |
| [recipes-a-playlist-shuffled-from-a-seed](recipes-a-playlist-shuffled-from-a-seed.kav) | recipes | positive | the same shuffled playlist for one seed |
| n/a | stages | | no contract to break, and the spec fixes no drawn value to compare across `run` and `test` |

Every item kept: conformance [random-shuffles-keep-every-item](../../../conformance/14-standard-library/random-shuffles-keep-every-item.kav).
