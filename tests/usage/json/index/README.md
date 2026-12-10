# json.index

`j["key"]` and `j[i]` give a field or an item, or `Null` when there is none, so reads chain and never panic. See spec [2.12](../../../../docs/spec/02-types/12-json.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-read-a-key](basic-read-a-key.kav) | basic | positive | `doc["key"]` gives the field of an Object |
| [forms-index-of-an-array](forms-index-of-an-array.kav) | forms | positive | `j[i]` reads an Array by position |
| n/a | layout | | No line break changes how a read works; the tool makes layout cases |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 5 rows | A key or index from a literal, a variable, arithmetic, a call, joined text |
| n/a | types | | It takes a `String` key or an `Int` index, both in inputs, and gives a `Json` |
| [nest-in-a-template](nest-in-a-template.kav) | nest | positive | A read item inside a template |
| [chain-deep-read](chain-deep-read.kav) | chain | positive | Key and index reads chain, and a method reads the end |
| [places-module-constant](places-module-constant.kav) | places | positive | A function reads a Json module constant |
| [mix-key-from-a-loop](mix-key-from-a-loop.kav) | mix | positive | Keys from a `for` loop, one of them missing |
| [mix-walk-a-path-in-a-while-loop.cases.toml](mix-walk-a-path-in-a-while-loop.cases.toml) | mix | positive, 5 rows | Keys of a record's list followed in a `while` loop, `break` at the first `Null` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 6 rows | Missing keys, indexes past the end, reads into a number |
| [misuse-dot-for-a-key](misuse-dot-for-a-key.kav) | misuse | negative | `doc.name`, as in JavaScript, is refused |
| n/a | fails | | Reading a `Json` never panics (2.12): a missing field reads as `Null` |
| [recipes-read-a-config](recipes-read-a-config.kav) | recipes | positive | Settings from a JSON config, each with a default |
| [recipes-commits-of-a-push](recipes-commits-of-a-push.kav) | recipes | positive | The commits of a push event, with missing authors |
| [recipes-weather-forecast](recipes-weather-forecast.kav) | recipes | positive | A forecast line for each day |
| [stages-past-the-end](stages-past-the-end.kav) | stages | positive | Past the end of a Json known while compiling is `null`, as for a parsed one |

Covered by conformance, not repeated: [json-reads-never-panic](../../../conformance/02-types/json-reads-never-panic.kav), [json-reads-find-each-objects-own-field](../../../conformance/02-types/json-reads-find-each-objects-own-field.kav).
