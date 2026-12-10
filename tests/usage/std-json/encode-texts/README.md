# std.json.encode_texts

`json.encode_texts(value) -> [String?]`: the fields of the record `value`, in the order written, each as `print` writes it (1.11), so `decode_texts` reads them back. A field that is `none` gives `none`, a `secret` field `"<secret>"`. A value that is not a record gives one text, its own. It can't fail. Spec [2.12](../../../../docs/spec/02-types/12-json.md#stdjson).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-fields-of-a-record](basic-fields-of-a-record.kav) | basic | positive | each field of a record as text |
| n/a | forms | | one form, with no named arguments |
| n/a | layout | | one argument; line breaks change nothing |
| n/a | inputs | | it takes any value; where the value comes from changes nothing, and types shows each kind |
| [types.cases.toml](types.cases.toml) | types | positive, 8 rows | each field type as text |
| [types-a-float32-and-a-default-read-back](types-a-float32-and-a-default-read-back.kav) | types | positive | a record read by `decode_texts`, a `Float32` and a default written back |
| [nest-count-the-fields](nest-count-the-fields.kav) | nest | positive | counted inside a template |
| [chain-join-a-line](chain-join-a-line.kav) | chain | positive | mapped and joined into one line |
| [places-in-a-lambda](places-in-a-lambda.kav) | places | positive | in a lambda given to map |
| [conformance: json-encode-texts-writes-fields-as-print-does](../../../conformance/02-types/json-encode-texts-writes-fields-as-print-does.kav) | mix | conformance | `NaN`, `-0.0`, `inf`, a secret field and a category together |
| [mix-round-trip-in-a-for-loop.cases.toml](mix-round-trip-in-a-for-loop.cases.toml) | mix | positive, 3 rows | read back with `decode_texts` in a `for` loop, a default and an optional field |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | values that are not records give one text |
| [misuse-try-where-nothing-fails](misuse-try-where-nothing-fails.kav) | misuse | warning | a `try` where nothing fails is a warning |
| [misuse-named-argument-it-lacks](misuse-named-argument-it-lacks.kav) | misuse | negative | a named argument it doesn't take |
| n/a | fails | | it never fails: every value has a printed form |
| [recipes-write-csv-lines](recipes-write-csv-lines.kav) | recipes | positive | records written as CSV lines |
| [recipes-product-table](recipes-product-table.kav) | recipes | positive | records written as table rows, `none` as a dash |
| [recipes-changed-fields](recipes-changed-fields.kav) | recipes | positive | the fields that changed between two versions |
| n/a | stages | | nothing in it is checked while compiling but its argument's type, and it can't fail |
