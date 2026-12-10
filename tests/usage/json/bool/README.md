# json.bool

`j.bool()` gives the value of a `Boolean` as a `Bool?`. See spec [2.12](../../../../docs/spec/02-types/12-json.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-read-a-field](basic-read-a-field.kav) | basic | positive | The value of a Json `Boolean` |
| n/a | forms | | One form: a method call on a `Json` |
| n/a | layout | | No line break changes the call; the tool makes layout cases |
| n/a | inputs | | It takes no argument |
| n/a | types | | It gives a `Bool?` only; other variants are in edges |
| [nest-in-a-condition](nest-in-a-condition.kav) | nest | positive | The condition of an `if`, with a default |
| [chain-count-an-array](chain-count-an-array.kav) | chain | positive | `list()` then `count` with `bool()` |
| [places-module-constant](places-module-constant.kav) | places | positive | A flag in a Json module constant |
| [mix-logic](mix-logic.kav) | mix | positive | Two flags joined with `and` and `not` |
| [mix-a-defaulted-field.cases.toml](mix-a-defaulted-field.cases.toml) | mix | positive, 5 rows | `if let` picks a field's default, a `match` on each flag, a lambda counts |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | `true`, `false`, the text `"true"`, `1`, null |
| [misuse-optional-condition](misuse-optional-condition.kav) | misuse | negative | A `Bool?` as an `if` condition |
| n/a | fails | | Reading a `Json` never fails (2.12): it gives `none` |
| [recipes-tasks-left](recipes-tasks-left.kav) | recipes | positive | List the to-do items not done |
| [recipes-feature-flags-on](recipes-feature-flags-on.kav) | recipes | positive | The flags switched on, ignoring non-booleans |
| [recipes-health-check-summary](recipes-health-check-summary.kav) | recipes | positive | Each service up, down or unknown |
| [stages-known-and-parsed](stages-known-and-parsed.kav) | stages | positive | The same result on a `Json` known while compiling and one parsed while running |
