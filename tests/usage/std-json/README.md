# std-json

The `std.json` module's functions (spec [2.12](../../../docs/spec/02-types/12-json.md#stdjson)): reading JSON text, decoding it into typed values, encoding values, and describing types and functions. It needs no capability. Each function has a folder. The `Json` value itself, its reading methods and `match` on it, are in [json/](../json/README.md).

Many rules of 2.12 already have conformance tests in [tests/conformance/02-types](../../conformance/02-types/README.md) (their names start with `json-`); each item's README links the ones it would otherwise repeat.

## Cases

| Item or file | Category or dimension | Cases | About |
|---|---|---|---|
| [parse/](parse/README.md) | `std.json.parse` | 26 | JSON text read into a `Json`, standard or with comments |
| [decode/](decode/README.md) | `std.json.decode` | 38 | JSON text read straight into a type, strictly |
| [decode-value/](decode-value/README.md) | `std.json.decode_value` | 21 | A `Json` value read into a type |
| [decode-fields/](decode-fields/README.md) | `std.json.decode_fields` | 17 | A record from field names and `Json` values, as a database row has them |
| [decode-texts/](decode-texts/README.md) | `std.json.decode_texts` | 27 | A record from one text for each field, as a CSV row has them |
| [encode-texts/](encode-texts/README.md) | `std.json.encode_texts` | 23 | A record's fields as texts, as `print` writes them |
| [of/](of/README.md) | `std.json.of` | 24 | Any value as a `Json` |
| [stringify/](stringify/README.md) | `std.json.stringify` | 17 | JSON text for any value, compact or indented |
| [schema/](schema/README.md) | `std.json.schema` | 18 | A type's JSON Schema, as a `Json` |
| [describe/](describe/README.md) | `std.json.describe` | 12 | A function's name, doc, parameters, result, error, capabilities and examples |
| [items/](items/README.md) | `std.json.items` | 20 | The items of a JSON array read one at a time as a stream |
| [forms-what-to-do-with-unknown-fields.cases.toml](forms-what-to-do-with-unknown-fields.cases.toml) | forms | 16 | `decode`, `decode_value`, `decode_fields` and `items` with `unknown:` left out, `CheckNames`, `Ignore` and `Refuse` |
| [mix-a-reader-that-lets-the-caller-choose](mix-a-reader-that-lets-the-caller-choose.kav) | mix | 1 | a program's own reader with an `unknown:` of its own |
