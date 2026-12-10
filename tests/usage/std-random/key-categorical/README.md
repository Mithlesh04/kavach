# std.random.Key.categorical

`key.categorical<T: Floating>(weights: [T]) -> Int`: an index of `weights`, each as likely as its weight. Weights are 0 or more and not all 0 (a `require`); a weight of 0 is never chosen. Spec [14.15](../../../../docs/spec/14-standard-library/15-random.md#keys).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-the-only-weight](basic-the-only-weight.kav) | basic | positive | one weight above 0 |
| [basic-the-spec-weights](basic-the-spec-weights.kav) | basic | positive | the spec's weights 0.1, 0.0 and 0.9: 0 or 2, here 2 |
| [forms-named-weights](forms-named-weights.kav) | forms | positive | `weights:` by name |
| n/a | layout | | made by the tool from other cases |
| [inputs-weights-from-a-variable](inputs-weights-from-a-variable.kav) | inputs | positive | a variable |
| [types-float32-weights](types-float32-weights.kav) | types | positive | `[Float32]` weights |
| [nest-as-an-index](nest-as-an-index.kav) | nest | positive | inside an index |
| [chain-many-draws-skip-zero](chain-many-draws-skip-zero.kav) | chain | positive | `fold`, `map`, `all` |
| [places-in-a-match-arm](places-in-a-match-arm.kav) | places | positive | in `match` arms |
| [mix-choose-an-enum-variant](mix-choose-an-enum-variant.kav) | mix | positive | indexes an enum's `all()` |
| [mix-with-other-features.matrix.toml](mix-with-other-features.matrix.toml) | mix | positive, 8 combinations | `match` with a guard, rounds with `fold` and `count`, a record method, errors, `??`, a lambda over `split`, a task, a union's variants |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 3 rows | one weight, tiny and huge weights |
| [misuse-whole-number-weights](misuse-whole-number-weights.kav) | misuse | negative | `[Int]` weights |
| [fails-a-negative-weight](fails-a-negative-weight.kav) | fails | failure | a negative weight |
| [recipes-pick-the-next-word](recipes-pick-the-next-word.kav) | recipes | positive | the next word of generated text |
| [recipes-a-loot-drop-table](recipes-a-loot-drop-table.kav) | recipes | positive | loot by weight, a 0 weight never dropped |
| [recipes-all-traffic-to-one-server](recipes-all-traffic-to-one-server.kav) | recipes | positive | one weight above 0 always chosen |
| [stages-a-known-negative-weight](stages-a-known-negative-weight.kav) | stages | negative | A negative weight written out is a compile error |

All weights 0, and the weights followed: conformance [random-key-categorical-needs-a-weight](../../../conformance/14-standard-library/random-key-categorical-needs-a-weight.kav), [random-key-categorical-follows-the-weights](../../../conformance/14-standard-library/random-key-categorical-follows-the-weights.kav).
