# std.random.seeded

`random.seeded(seed: Int) { … }`: runs its block with every `std.random` function drawing from `seed` (xoshiro256**, seeded by SplitMix64), so the same seed gives the same numbers on every machine. It still needs `uses Random`. Spec [14.15](../../../../docs/spec/14-standard-library/15-random.md#seeded).

The spec fixes the generator but gives no drawn values, so cases compare two runs instead of printing numbers.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-same-seed-same-rolls](basic-same-seed-same-rolls.kav) | basic | positive | two blocks with one seed agree |
| n/a | forms | | one way to write it: a call with a block |
| n/a | layout | | made by the tool from other cases |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 4 rows | a literal, a variable, an expression, a call |
| [types-a-record-from-the-block](types-a-record-from-the-block.kav) | types | positive | the block gives a record |
| [nest-in-a-lambda](nest-in-a-lambda.kav) | nest | positive | inside `map`'s lambda |
| [chain-shuffle-then-sort](chain-shuffle-then-sort.kav) | chain | positive | its result sorted |
| [places-inside-a-spawned-task](places-inside-a-spawned-task.kav) | places | positive | run by a spawned task |
| [mix-in-a-test-block](mix-in-a-test-block.kav) | mix | positive | under `kavach test`, the seed wins over the fake |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | 0, -1, `Int`'s ends |
| [misuse-a-public-function-without-random](misuse-a-public-function-without-random.kav) | misuse | negative | `uses Random` left out |
| n/a | fails | | the spec names no failure: every `Int` is a seed |
| [recipes-a-level-from-a-seed](recipes-a-level-from-a-seed.kav) | recipes | positive | a game level every player shares |
| [recipes-a-dungeon-map](recipes-a-dungeon-map.kav) | recipes | positive | a dungeon map that repeats |
| [recipes-loot-in-a-nested-seed](recipes-loot-in-a-nested-seed.kav) | recipes | positive | an inner seed leaves the outer numbers alone |
| n/a | stages | | every `Int` is a seed, and the seed wins over the `Random` fake, so `test` gives what `run` does ([mix-in-a-test-block](mix-in-a-test-block.kav)) |

Nested seeds, and every function following the seed: conformance [a-seed-gives-the-same-numbers](../../../conformance/14-standard-library/a-seed-gives-the-same-numbers.kav), [an-inner-seed-leaves-the-outer-where-it-was](../../../conformance/14-standard-library/an-inner-seed-leaves-the-outer-where-it-was.kav), [every-random-function-follows-the-seed](../../../conformance/14-standard-library/every-random-function-follows-the-seed.kav).
