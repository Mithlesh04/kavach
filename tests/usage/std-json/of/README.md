# std.json.of

`json.of(value, big_as_text: false) -> Json`: any value as a `Json`. Records are objects with their fields in declared order, lists, sets and tuples arrays, optionals their value or `null`, `Bytes` base64 text; `big_as_text: true` writes each `BigInt` and `Decimal` as text. It can't fail. Spec [2.12](../../../../docs/spec/02-types/12-json.md#stdjson).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-record](basic-a-record.kav) | basic | positive | a record as a Json object |
| [conformance: json-big-as-text-writes-bigint-and-decimal-as-text](../../../conformance/02-types/json-big-as-text-writes-bigint-and-decimal-as-text.kav) | forms | conformance | with `big_as_text: true` |
| n/a | layout | | one argument; line breaks change nothing |
| n/a | inputs | | it takes any value; where the value comes from changes nothing, and types shows each kind |
| [types.cases.toml](types.cases.toml) | types | positive, 8 rows | `Char`, `Bytes`, `Decimal`, `BigInt`, `UInt8`, a tuple, nested lists, a dict |
| [types-whole-number-keys-read-back](types-whole-number-keys-read-back.kav) | types | positive | whole-number keys written as text, and read back |
| [nest-read-a-key](nest-read-a-key.kav) | nest | positive | a key read in the same expression |
| [chain-keys-of-the-object](chain-keys-of-the-object.kav) | chain | positive | read as a dict, its keys listed |
| [places-module-constant](places-module-constant.kav) | places | positive | a module constant |
| [conformance: json-of-encodes-typed-values](../../../conformance/02-types/json-of-encodes-typed-values.kav) | mix | conformance | records, unions, optionals and dicts together |
| [mix-records-mapped-then-matched.cases.toml](mix-records-mapped-then-matched.cases.toml) | mix | positive, 3 rows | in a lambda over records with a union and an optional, then matched |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 6 rows | empty text, Unicode, a quote, the largest and smallest `Int`, zero |
| [edges-a-line-break](edges-a-line-break.kav) | edges | positive | a line break in text is written as the two characters `\n` |
| [conformance: json-of-an-empty-list](../../../conformance/02-types/json-of-an-empty-list.kav) | edges | conformance | an empty list |
| [conformance: json-infinities-are-written-as-null](../../../conformance/02-types/json-infinities-are-written-as-null.kav) | edges | conformance | `NaN` and infinities are `null` |
| [conformance: json-keys-are-written-as-text](../../../conformance/02-types/json-keys-are-written-as-text.kav) | edges | conformance | dict keys of other types |
| [conformance: json-of-a-function-is-its-printed-form](../../../conformance/02-types/json-of-a-function-is-its-printed-form.kav) | edges | conformance | a function is its printed form |
| [misuse-indent-is-for-stringify](misuse-indent-is-for-stringify.kav) | misuse | negative | `indent:` belongs to `stringify` |
| n/a | fails | | it never fails: every value has a JSON form (2.12) |
| [recipes-reply-body](recipes-reply-body.kav) | recipes | positive | the body of a web reply |
| [recipes-api-error-body](recipes-api-error-body.kav) | recipes | positive | each API error as a JSON body |
| [recipes-metrics-snapshot](recipes-metrics-snapshot.kav) | recipes | positive | a snapshot of a server's metrics as JSON |
| n/a | stages | | nothing in it is checked while compiling but its argument's type, and it can't fail |
