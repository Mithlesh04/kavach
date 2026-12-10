# std.random.int

`random.int(from: Int, until: Int) -> Int uses Random`: a whole number from `from` up to, not including, `until`, each equally likely; `until` must be greater than `from` (a `require`). Spec [14.15](../../../../docs/spec/14-standard-library/15-random.md).

The numbers come from the system, so every case checks a property the spec gives (in range, repeats under a seed), never a drawn value.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-roll-a-die](basic-roll-a-die.kav) | basic | positive | 1 to 6 |
| [forms-named-arguments](forms-named-arguments.kav) | forms | positive | `from:` and `until:` by name |
| n/a | layout | | made by the tool from other cases |
| [inputs-bounds-from-names](inputs-bounds-from-names.kav) | inputs | positive | variables, expressions, a length |
| n/a | types | | it takes and gives `Int` only |
| [nest-as-an-index](nest-as-an-index.kav) | nest | positive | inside an index |
| [chain-many-rolls-stay-in-range](chain-many-rolls-stay-in-range.kav) | chain | positive | `map`, then `all` |
| [places-inside-a-spawned-task](places-inside-a-spawned-task.kav) | places | positive | in a `spawn` |
| [mix-roll-until-a-six](mix-roll-until-a-six.kav) | mix | positive | in a `while` condition |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | ranges of one value, up to `Int`'s ends |
| [misuse-float-bounds](misuse-float-bounds.kav) | misuse | negative | `Float` bounds |
| [fails-until-below-from](fails-until-below-from.kav) | fails | failure | bounds the wrong way round |
| [recipes-roll-two-dice](recipes-roll-two-dice.kav) | recipes | positive | two dice added |
| [recipes-deal-a-hand-of-cards](recipes-deal-a-hand-of-cards.kav) | recipes | positive | five different cards from 52 |
| [recipes-backoff-before-a-retry](recipes-backoff-before-a-retry.kav) | recipes | positive | a retry delay in a doubling range, with contracts |
| [stages-known-bounds-the-wrong-way](stages-known-bounds-the-wrong-way.kav) | stages | negative | bounds known while compiling the wrong way round are refused (7.7); worked out while running they panic ([fails-until-below-from](fails-until-below-from.kav)) |

An empty range, the capability and a range over every `Int`: conformance [random-ranges-must-hold-a-number](../../../conformance/14-standard-library/random-ranges-must-hold-a-number.kav), [random-needs-the-random-capability](../../../conformance/14-standard-library/random-needs-the-random-capability.kav), [random-ranges-may-span-every-int](../../../conformance/14-standard-library/random-ranges-may-span-every-int.kav).
