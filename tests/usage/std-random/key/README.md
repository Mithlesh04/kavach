# std.random.key

`random.key(seed: Int) -> Key`: the key for `seed`. A `random.Key` is a record of two `UInt32`s, `high` and `low`, the seed's top and bottom 32 bits. Keyed functions need no capability. Spec [14.15](../../../../docs/spec/14-standard-library/15-random.md#keys).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-print-a-key](basic-print-a-key.kav) | basic | positive | prints as a record |
| [forms-named-seed](forms-named-seed.kav) | forms | positive | `seed:` by name |
| n/a | layout | | made by the tool from other cases |
| [inputs-a-shifted-seed](inputs-a-shifted-seed.kav) | inputs | positive | an expression, a variable |
| [types-a-key-in-a-record](types-a-key-in-a-record.kav) | types | positive | a `random.Key` field |
| [nest-in-a-comparison](nest-in-a-comparison.kav) | nest | positive | compared in interpolation |
| [chain-fold-gives-another-key](chain-fold-gives-another-key.kav) | chain | positive | `fold`, then `uniform` |
| [places-a-public-function-without-random](places-a-public-function-without-random.kav) | places | positive | a `pub fn` with no `uses` |
| [mix-a-key-for-each-seed-in-a-loop](mix-a-key-for-each-seed-in-a-loop.kav) | mix | positive | in a `for` loop, reading its fields |
| [mix-with-other-features.matrix.toml](mix-with-other-features.matrix.toml) | mix | positive, 10 combinations | a module constant, `match` with a guard, optionals, collections, a record, a union and a frozen list, errors, `while`, tasks, a channel, a closure |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 6 rows | 0, 2^32 - 1, 2^32, `Int`'s ends, -2 |
| [misuse-no-seed](misuse-no-seed.kav) | misuse | negative | no seed |
| n/a | fails | | the spec names no failure: every `Int` is a seed |
| [recipes-an-experiment-that-repeats](recipes-an-experiment-that-repeats.kav) | recipes | positive | an experiment run again from its seed |
| [recipes-experiments-keep-their-keys](recipes-experiments-keep-their-keys.kav) | recipes | positive | keys kept in experiment records, printed |
| [recipes-tasks-draw-what-the-key-says](recipes-tasks-draw-what-the-key-says.kav) | recipes | positive | tasks draw the same numbers from one key |
| n/a | stages | | every `Int` is a seed and keys need no capability: every stage gives the same |

7, 2^32 + 5 and -1: conformance [random-key-is-a-record-of-two-words](../../../conformance/14-standard-library/random-key-is-a-record-of-two-words.kav).
