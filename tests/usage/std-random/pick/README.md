# std.random.pick

`random.pick<T>(items: [T]) -> T? uses Random`: one of `items`, each equally likely; `none` when there are none. Spec [14.15](../../../../docs/spec/14-standard-library/15-random.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-one-of-the-items](basic-one-of-the-items.kav) | basic | positive | one of three |
| [forms-named-argument](forms-named-argument.kav) | forms | positive | `items:` by name |
| n/a | layout | | made by the tool from other cases |
| [inputs-records-and-a-call](inputs-records-and-a-call.kav) | inputs | positive | records, a call's list |
| [types-a-list-of-tuples](types-a-list-of-tuples.kav) | types | positive | an optional tuple |
| [nest-with-a-default](nest-with-a-default.kav) | nest | positive | `?? default` in a message |
| [chain-then-upper](chain-then-upper.kav) | chain | positive | `?.upper()` |
| [places-in-a-for-loop](places-in-a-for-loop.kav) | places | positive | in a `for` loop |
| [mix-an-enum-and-match](mix-an-enum-and-match.kav) | mix | positive | an enum's variants, then `match` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 2 rows | one empty text, equal items |
| [misuse-text-for-a-list](misuse-text-for-a-list.kav) | misuse | negative | text is refused |
| n/a | fails | | the spec names no failure: no items give `none` |
| [recipes-a-random-greeting](recipes-a-random-greeting.kav) | recipes | positive | a greeting for a user |
| [recipes-assign-a-reviewer](recipes-assign-a-reviewer.kav) | recipes | positive | a reviewer who isn't the author |
| [recipes-tip-of-the-day](recipes-tip-of-the-day.kav) | recipes | positive | the same tip all day, from a seed |
| n/a | stages | | no contract to break, and the spec fixes no drawn value to compare across `run` and `test` |

Picking from no items and one item: conformance [random-pick-from-nothing-is-none](../../../conformance/14-standard-library/random-pick-from-nothing-is-none.kav).
