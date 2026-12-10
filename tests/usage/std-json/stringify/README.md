# std.json.stringify

`json.stringify(value, indent: 0, big_as_text: false) -> String`: JSON text for any value, written as `json.of` would make it. `indent` above 0 puts each field and item on its own line, indented by that many spaces for each level. It can't fail. Spec [2.12](../../../../docs/spec/02-types/12-json.md#stdjson).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-record](basic-a-record.kav) | basic | positive | a record as compact JSON text |
| [forms-indent-and-big-as-text](forms-indent-and-big-as-text.kav) | forms | positive | both named arguments together |
| n/a | layout | | the arguments' layout changes nothing; the layout of the text it writes is `indent`, in edges |
| [inputs-indent-from-a-setting](inputs-indent-from-a-setting.kav) | inputs | positive | the indent from a value worked out while running |
| [types-dates-written-in-utc](types-dates-written-in-utc.kav) | types | positive | a `Date` as ISO text, a `DateTime` in UTC with a `Z`; every other type `json.of` takes: [of/types.cases.toml](../of/types.cases.toml) |
| [conformance: json-writes-and-reads-variant-text](../../../conformance/02-types/json-writes-and-reads-variant-text.kav) | types | conformance | variants that carry text written as it |
| [conformance: json-of-a-range-is-its-printed-form](../../../conformance/02-types/json-of-a-range-is-its-printed-form.kav) | types | conformance | a range field written as its printed form |
| [nest-count-the-characters](nest-count-the-characters.kav) | nest | positive | measured inside a template |
| [chain-to-bytes](chain-to-bytes.kav) | chain | positive | turned into bytes to send |
| [places-in-a-lambda](places-in-a-lambda.kav) | places | positive | in a lambda given to map |
| [conformance: json-stringify-hides-secret-fields-in-lists](../../../conformance/02-types/json-stringify-hides-secret-fields-in-lists.kav) | mix | conformance | secret fields inside lists |
| [mix-a-record-of-collections.cases.toml](mix-a-record-of-collections.cases.toml) | mix | positive, 4 rows | a record holding a module constant's record, a dict, a set, a tuple and an optional |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | indent 0 and 1, a bare text and number, Unicode |
| [conformance: json-stringify-writes-every-kind-of-value](../../../conformance/02-types/json-stringify-writes-every-kind-of-value.kav) | edges | conformance | every kind of value, compact and indented |
| [misuse-indent-as-text](misuse-indent-as-text.kav) | misuse | negative | `indent` is a number |
| n/a | fails | | it never fails: every value has a JSON form (2.12) |
| [recipes-json-lines-log](recipes-json-lines-log.kav) | recipes | positive | a log written as JSON lines |
| [recipes-save-game-state](recipes-save-game-state.kav) | recipes | positive | a game's state saved as JSON text |
| [recipes-cache-key-for-a-query](recipes-cache-key-for-a-query.kav) | recipes | positive | a query's JSON text used as a cache key |
| n/a | stages | | nothing in it is checked while compiling but its arguments' types, and it can't fail |
