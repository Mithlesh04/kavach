# unknown

`Unknown` holds one value of any type, which keeps its type. Nothing can be done with it until `is` or `match` checks that type; printing, `==`, keeping it and JSON work without a check. See spec [2.23](../../../docs/spec/02-types/23-unknown.md).

| Item or file | Category or dimension | Cases | About |
|---|---|---|---|
| n/a | limits | | It holds what its value's type holds |
| n/a | literals | | `Unknown` has no literals: any value goes in |
| [declare.cases.toml](declare.cases.toml) | declare | one row per built-in type | Each type goes in and keeps its type |
| [declare-places.cases.toml](declare-places.cases.toml) | declare | 5 rows | List items, dict values, a tuple's part, an optional, a whole list |
| [declare-field-and-parameter](declare-field-and-parameter.kav) | declare | 1 case | A record field and a parameter |
| [convert.cases.toml](convert.cases.toml) | convert | 6 rows | Out as text, a template, and after `is` |
| [convert-json.cases.toml](convert-json.cases.toml) | convert | 4 rows | JSON of the value it holds |
| [convert-past.cases.toml](convert-past.cases.toml) | convert | 5 rows | Never out on its own |
| [ops.cases.toml](ops.cases.toml) | ops | 6 rows | `==` and `!=`: same type and equal value |
| [ops-past.cases.toml](ops-past.cases.toml) | ops | 5 rows | Index, operators, order, conversion, a field |
| [is/](is/README.md) | item | 12 cases | `unknown.is`: check the type it holds |
| [match/](match/README.md) | item | 11 cases | `unknown.match`: type arms |

Covered by conformance, not repeated: [an-unknown-holds-any-value-checked-by-type](../../conformance/02-types/an-unknown-holds-any-value-checked-by-type.kav), [an-unknown-keeps-the-whole-type-of-its-value](../../conformance/02-types/an-unknown-keeps-the-whole-type-of-its-value.kav), [a-value-with-no-type-yet-is-not-an-unknown](../../conformance/02-types/a-value-with-no-type-yet-is-not-an-unknown.kav), [an-unknown-can-be-a-dict-key](../../conformance/02-types/an-unknown-can-be-a-dict-key.kav), [an-unknown-fits-no-other-type](../../conformance/02-types/an-unknown-fits-no-other-type.kav), [json-writes-what-an-unknown-holds](../../conformance/02-types/json-writes-what-an-unknown-holds.kav), [json-does-not-decode-into-an-unknown](../../conformance/02-types/json-does-not-decode-into-an-unknown.kav), [unknown-equality-never-converts](../../conformance/02-types/unknown-equality-never-converts.kav), [a-method-on-an-unknown-is-a-compile-error](../../conformance/02-types/a-method-on-an-unknown-is-a-compile-error.kav).
