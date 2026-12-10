# partial.has

`changes.has(field)` on a `partial` value (2.24): `true` when the field was given a value or cleared, `false` when it was left out. The argument is a field name, not an expression. See spec [2.24](../../../../docs/spec/02-types/24-types-made-from-types.md#given-left-out-or-cleared).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-given-field](basic-given-field.kav) | basic | positive | A field given a value |
| n/a | forms | | One way to write it: `changes.has(name)` |
| n/a | layout | | Made by the tool from the other cases |
| n/a | inputs | | The argument is a field name, never a value: its states are the rows of edges |
| n/a | types | | It takes any `partial` value and gives a `Bool` |
| [nest-in-a-condition](nest-in-a-condition.kav) | nest | positive | Inside an `if` condition |
| [chain-after-without](chain-after-without.kav) | chain | positive | After `without`, states kept |
| [places-in-a-lambda](places-in-a-lambda.kav) | places | positive | Inside a lambda given to `count` |
| [mix-matches-what-with-changes](mix-matches-what-with-changes.kav) | mix | positive | `with` changes what `has` says |
| [mix-with-features.cases.toml](mix-with-features.cases.toml) | mix | positive, 4 rows | In a match guard, joined with `or` in an `if`, in a template, in example lines |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | Given, cleared, left out |
| [misuse-on-a-plain-record](misuse-on-a-plain-record.kav) | misuse | negative | On a record that isn't `partial` |
| [misuse-field-it-lacks](misuse-field-it-lacks.kav) | misuse | negative | A name that isn't a field |
| n/a | fails | | Worked out when compiling: nothing fails while running |
| [recipes-list-changed-fields](recipes-list-changed-fields.kav) | recipes | positive | The names of the fields a change touches |
| [recipes-refuse-locked-fields](recipes-refuse-locked-fields.kav) | recipes | positive | a change refused when it touches a locked field |
| [recipes-read-a-patch-body](recipes-read-a-patch-body.kav) | recipes | positive | what a JSON patch body changes, from has |
| n/a | stages | | Its argument is a field name, never a value, so nothing is worked out differently at any stage |
