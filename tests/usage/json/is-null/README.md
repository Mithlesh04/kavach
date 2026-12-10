# json.is_null

`j.is_null()` gives `true` when `j` is `Null`, as a missing key or index reads. See spec [2.12](../../../../docs/spec/02-types/12-json.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-null-and-a-number](basic-null-and-a-number.kav) | basic | positive | A null field and a number |
| n/a | forms | | One form: a method call on a `Json` |
| n/a | layout | | No line break changes the call; the tool makes layout cases |
| n/a | inputs | | It takes no argument |
| n/a | types | | It gives a `Bool`, never an optional; other variants are in edges |
| [nest-in-a-condition](nest-in-a-condition.kav) | nest | positive | Tells a missing field in an `if` |
| [chain-count-nulls](chain-count-nulls.kav) | chain | positive | `list()` then `count` with `is_null()` |
| [places-while-condition](places-while-condition.kav) | places | positive | The condition of a `while` that walks nested objects |
| [mix-contains-key](mix-contains-key.kav) | mix | positive | With `contains_key`, to tell a null field from a missing one |
| [mix-guard-in-a-match-arm.cases.toml](mix-guard-in-a-match-arm.cases.toml) | mix | positive, 4 rows | The guard of a `match` arm in a `for` over an object |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | Null, zero, empty text, an empty array, `false` |
| [misuse-key-as-argument](misuse-key-as-argument.kav) | misuse | negative | The key given as an argument |
| n/a | fails | | Reading a `Json` never fails (2.12) |
| [recipes-drop-null-fields](recipes-drop-null-fields.kav) | recipes | positive | Keep the fields of a row that hold a value |
| [recipes-unanswered-questions](recipes-unanswered-questions.kav) | recipes | positive | Unanswered questions on each survey sheet |
| [recipes-patch-sent-fields](recipes-patch-sent-fields.kav) | recipes | positive | Only the fields a patch sends are changed |
| [stages-known-and-parsed](stages-known-and-parsed.kav) | stages | positive | The same result on a `Json` known while compiling and one parsed while running |
