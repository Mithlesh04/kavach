# json.object

`j.object()` gives the fields of an `Object` as a `{String: Json}?`, keys in order. See spec [2.12](../../../../docs/spec/02-types/12-json.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-field-names](basic-field-names.kav) | basic | positive | The fields of a Json `Object` as a dict |
| n/a | forms | | One form: a method call on a `Json` |
| n/a | layout | | No line break changes the call; the tool makes layout cases |
| n/a | inputs | | It takes no argument |
| n/a | types | | It gives a `{String: Json}?` only; other variants are in edges |
| [nest-in-a-template](nest-in-a-template.kav) | nest | positive | The dict read inside a template |
| [chain-change-and-rebuild](chain-change-and-rebuild.kav) | chain | positive | Change the dict, then build a new `Json` with `json.of` |
| [places-in-a-lambda](places-in-a-lambda.kav) | places | positive | In a lambda given to `map` |
| [mix-for-over-fields](mix-for-over-fields.kav) | mix | positive | A `for` over each key and value |
| [mix-guard-into-a-dict.cases.toml](mix-guard-into-a-dict.cases.toml) | mix | positive, 5 rows | A `match` with a `none` arm and a guard keeps fields in a dict |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | One field, keys in order, an array, null |
| [misuse-optional-as-dict](misuse-optional-as-dict.kav) | misuse | negative | An optional dict given where a dict goes |
| n/a | fails | | Reading a `Json` never fails (2.12): it gives `none` |
| [recipes-query-string](recipes-query-string.kav) | recipes | positive | Build a query string from an object's fields |
| [recipes-merge-config-with-defaults](recipes-merge-config-with-defaults.kav) | recipes | positive | A config merged over its defaults |
| [recipes-labelled-fields](recipes-labelled-fields.kav) | recipes | positive | An object's fields shown with friendly labels |
| [stages-known-and-parsed](stages-known-and-parsed.kav) | stages | positive | The same result on a `Json` known while compiling and one parsed while running |

Changing a `Json` object in place (`doc["name"] = "Liam"`) is undecided (chapter 2, Open questions), so no case does it.
