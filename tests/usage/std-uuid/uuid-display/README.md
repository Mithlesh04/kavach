# std.uuid.Uuid.display

`u.display() -> String`: the UUID's text, lower case, in groups of 8, 4, 4, 4 and 12 digits. A `Uuid` is `Display` (1.11), so `print(u)` and `` `{u}` `` write the same text. Spec [14.36](../../../../docs/spec/14-standard-library/36-uuid.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-lower-case-text](basic-lower-case-text.kav) | basic | positive | upper case in, lower case out |
| [forms.cases.toml](forms.cases.toml) | forms | positive, 4 rows | `print`, a template, `display()`, `String(id)` |
| n/a | layout | | made by the tool from other cases |
| n/a | inputs | | it takes nothing |
| n/a | types | | it reads a `Uuid` and gives a `String` |
| n/a | nest | | [forms.cases.toml](forms.cases.toml) has it inside a template and a conversion |
| [chain-upper-then-parse](chain-upper-then-parse.kav) | chain | positive | `upper`, then `parse` |
| [places-joined-in-a-lambda](places-joined-in-a-lambda.kav) | places | positive | inside `map`'s lambda |
| n/a | mix | | [chain-upper-then-parse](chain-upper-then-parse.kav) mixes it with `try` and `==` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | nil, max, a negative `high`, `Int`'s ends, every digit |
| [misuse-added-to-text](misuse-added-to-text.kav) | misuse | negative | `"order " + id` |
| n/a | fails | | every `Uuid` has a text |
| [recipes-a-file-name-from-an-id](recipes-a-file-name-from-an-id.kav) | recipes | positive | a file name from an id |
| [recipes-short-code-on-a-receipt](recipes-short-code-on-a-receipt.kav) | recipes | positive | a short code for a receipt |
| [recipes-an-event-as-a-log-line-and-json](recipes-an-event-as-a-log-line-and-json.kav) | recipes | positive | an id in a log line and in JSON |
| n/a | stages | | it writes bits while running; no stage changes it |
