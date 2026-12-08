# json

`Json`, the built-in union for data whose shape is known only while the program runs: its literals, its reading methods, `match` on its variants, and how it prints and compares. See spec [2.12](../../../docs/spec/02-types/12-json.md). The functions of `std.json` (`parse`, `decode`, `stringify`, `schema`, `describe`, …) appear here only where a `Json` value is made or read; as items of their own they are in [std-json/](../std-json/README.md).

## Cases

| Item or file | Category or dimension | Cases | About |
|---|---|---|---|
| [declare.cases.toml](declare.cases.toml) | declare | 5 | A `Json` in a `const`, a `let`, a list, a dict, an optional |
| [declare-record-field](declare-record-field.kav) | declare | 1 | A record field of type `Json` |
| [declare-parameter](declare-parameter.kav) | declare | 1 | A `Json` parameter given a literal |
| [literals.cases.toml](literals.cases.toml) | literals | 13 | Literals that become `Json`, a call inside one, the variants written out |
| [convert.cases.toml](convert.cases.toml) | convert | 7 | Parsed text to compact text, to typed values, back with `json.of` |
| [ops.cases.toml](ops.cases.toml) | ops | 6 | `==` and `!=`: variant and contents, key order not counted |
| [ops-past.cases.toml](ops-past.cases.toml) | ops | 2 | No arithmetic, no order: refused |
| [ops-equal-to-a-literal](ops-equal-to-a-literal.kav) | ops | positive | A literal compared with a Json becomes a Json, so a field can be compared with a number or text as written |
| [limits.cases.toml](limits.cases.toml) | limits | 6 | A `Number` keeps the digits it was written with |
| [index/](index/README.md) | `json.index`: `j["key"]`, `j[i]` | 20 | Read a field or an item, `Null` when there is none |
| [text/](text/README.md) | `json.text` | 15 | The text of a `Text`, as a `String?` |
| [int/](int/README.md) | `json.int` | 14 | A whole `Number` that fits `Int`, as an `Int?` |
| [bigint/](bigint/README.md) | `json.bigint` | 14 | A whole `Number` of any size, or text holding one, as a `BigInt?` |
| [float/](float/README.md) | `json.float` | 14 | A `Number` as the nearest `Float`, as a `Float?` |
| [decimal/](decimal/README.md) | `json.decimal` | 14 | A `Number` exactly, or text holding one, as a `Decimal?` |
| [bool/](bool/README.md) | `json.bool` | 13 | The value of a `Boolean`, as a `Bool?` |
| [list/](list/README.md) | `json.list` | 13 | The items of an `Array`, as a `[Json]?` |
| [object/](object/README.md) | `json.object` | 12 | The fields of an `Object`, as a `{String: Json}?` |
| [is-null/](is-null/README.md) | `json.is_null` | 13 | Whether a value is `Null` |
| [len/](len/README.md) | `json.len` | 13 | The items or fields, 0 for other variants |
| [match/](match/README.md) | `match` on a `Json` | 11 | Arms for `Json`'s variants |

Covered by conformance, not repeated: [json-literals-build-values](../../conformance/02-types/json-literals-build-values.kav), [json-literals-encode-typed-values-inside](../../conformance/02-types/json-literals-encode-typed-values-inside.kav) (records and unions inside a literal), [json-objects-are-equal-whatever-the-key-order](../../conformance/02-types/json-objects-are-equal-whatever-the-key-order.kav), [json-numbers-keep-their-digits](../../conformance/02-types/json-numbers-keep-their-digits.kav).
