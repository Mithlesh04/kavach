# json.text

`j.text()` gives the text of a `Text` as a `String?`, and `none` for every other variant. See spec [2.12](../../../../docs/spec/02-types/12-json.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-read-a-field](basic-read-a-field.kav) | basic | positive | The text a Json `Text` holds, with a default |
| n/a | forms | | One form: a method call on a `Json` |
| n/a | layout | | No line break changes the call; the tool makes layout cases |
| n/a | inputs | | It takes no argument |
| n/a | types | | It gives a `String?` only; every variant it is called on is in edges |
| [nest-in-a-template](nest-in-a-template.kav) | nest | positive | Inside a template, with a default |
| [chain-then-upper](chain-then-upper.kav) | chain | positive | `?.upper()` on what `text()` gives |
| [places-function-result](places-function-result.kav) | places | positive | A function's result |
| [mix-if-let](mix-if-let.kav) | mix | positive | With `if let` and `split` |
| [mix-optional-field-of-a-record.cases.toml](mix-optional-field-of-a-record.cases.toml) | mix | positive, 4 rows | Fills a record's optional field in a lambda, read with `?.` and `??` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 7 rows | Empty text, Unicode, and variants that are not `Text` |
| [misuse-optional-as-text](misuse-optional-as-text.kav) | misuse | negative | A `String?` given where a `String` goes |
| n/a | fails | | Reading a `Json` never fails (2.12): it gives `none` |
| [recipes-greet-users](recipes-greet-users.kav) | recipes | positive | Greet each user by name, or as a guest |
| [recipes-slugs-from-titles](recipes-slugs-from-titles.kav) | recipes | positive | URL slugs made from article titles |
| [recipes-users-in-a-city](recipes-users-in-a-city.kav) | recipes | positive | The users who live in one city |
| [stages-known-and-parsed](stages-known-and-parsed.kav) | stages | positive | The same result on a `Json` known while compiling and one parsed while running |
