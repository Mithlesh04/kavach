# std.json.stringify

`json.stringify(value, indent: 0, big_as_text: false) -> String`: JSON text for any value, written as `json.of` would make it. `indent` above 0 puts each field and item on its own line, indented by that many spaces for each level. It can't fail. Spec [2.12](../../../../docs/spec/02-types/12-json.md#stdjson).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-record](basic-a-record.kav) | basic | positive | a record as compact JSON text |
| [forms-indent-and-big-as-text](forms-indent-and-big-as-text.kav) | forms | positive | both named arguments together |
| n/a | layout | | the arguments' layout changes nothing; the layout of the text it writes is `indent`, in edges |
| [inputs-indent-from-a-setting](inputs-indent-from-a-setting.kav) | inputs | positive | the indent from a value worked out while running |
| n/a | types | | it writes every type `json.of` takes: [of/types.cases.toml](../of/types.cases.toml) and the conformance test below |
| [nest-count-the-characters](nest-count-the-characters.kav) | nest | positive | measured inside a template |
| [chain-to-bytes](chain-to-bytes.kav) | chain | positive | turned into bytes to send |
| [places-in-a-lambda](places-in-a-lambda.kav) | places | positive | in a lambda given to map |
| [conformance: json-stringify-hides-secret-fields-in-lists](../../../conformance/02-types/json-stringify-hides-secret-fields-in-lists.kav) | mix | conformance | secret fields inside lists |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | indent 0 and 1, a bare text and number, Unicode |
| [conformance: json-stringify-writes-every-kind-of-value](../../../conformance/02-types/json-stringify-writes-every-kind-of-value.kav) | edges | conformance | every kind of value, compact and indented |
| [misuse-indent-as-text](misuse-indent-as-text.kav) | misuse | negative | `indent` is a number |
| n/a | fails | | it never fails: every value has a JSON form (2.12) |
| [recipes-json-lines-log](recipes-json-lines-log.kav) | recipes | positive | a log written as JSON lines |
| n/a | stages | | nothing in it is checked while compiling but its arguments' types, and it can't fail |
