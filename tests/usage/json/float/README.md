# json.float

`j.float()` gives a `Number` as the nearest `Float`, or `none` past `Float`'s range or for another variant. See spec [2.12](../../../../docs/spec/02-types/12-json.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-read-a-field](basic-read-a-field.kav) | basic | positive | A Json `Number` as the nearest `Float` |
| n/a | forms | | One form: a method call on a `Json` |
| n/a | layout | | No line break changes the call; the tool makes layout cases |
| n/a | inputs | | It takes no argument |
| n/a | types | | It gives a `Float?` only; `decimal()` reads exactly |
| [nest-in-a-template](nest-in-a-template.kav) | nest | positive | Multiplied inside a template |
| [chain-map-an-array](chain-map-an-array.kav) | chain | positive | `list()` then `map` with `float()` |
| [places-match-arm](places-match-arm.kav) | places | positive | In the arms of a `match` |
| [mix-if-expression](mix-if-expression.kav) | mix | positive | Compared in an `if` expression |
| [mix-record-method-and-module-constant.cases.toml](mix-record-method-and-module-constant.cases.toml) | mix | positive, 5 rows | Fills a record whose method uses a module constant |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 6 rows | A whole number, an exponent, past the range, text, null |
| [misuse-into-a-decimal](misuse-into-a-decimal.kav) | misuse | negative | A `Float` given where a `Decimal` goes |
| n/a | fails | | Reading a `Json` never fails (2.12): past the range it gives `none` |
| [recipes-average-rating](recipes-average-rating.kav) | recipes | positive | The average star rating of reviews |
| [recipes-highest-reading](recipes-highest-reading.kav) | recipes | positive | The highest of a sensor's readings, skipping nulls |
| [recipes-celsius-to-fahrenheit](recipes-celsius-to-fahrenheit.kav) | recipes | positive | Each city's temperature in Fahrenheit |
| [stages-known-and-parsed](stages-known-and-parsed.kav) | stages | positive | The same result on a `Json` known while compiling and one parsed while running |
