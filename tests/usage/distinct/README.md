# distinct

`type NetId = distinct Int` makes a type that holds a built-in number, `Bool`, `Char` or `String` and is never mixed with it or with another distinct type. It is made with `NetId(7)`, read back with `.value`, compares and prints as the value it holds, and has no arithmetic. See spec [2.21](../../../docs/spec/02-types/21-distinct-types.md).

Float types are left out of `ops.cases.toml`: `==` on floats worked out while running warns (1.8), and whether a float made into a distinct value counts as a constant there is not said.

| Item or file | Category or dimension | Cases | About |
|---|---|---|---|
| [limits.cases.toml](limits.cases.toml) | limits | one row per whole-number type | The held type's smallest and largest |
| [limits-past.cases.toml](limits-past.cases.toml) | limits | one row per whole-number type | One past the largest panics |
| [literals.cases.toml](literals.cases.toml) | literals | 5 rows | Made from a literal, arithmetic, a call, another's value |
| [literals-past.cases.toml](literals-past.cases.toml) | literals | 5 rows | Made from a value of another type |
| [declare.cases.toml](declare.cases.toml) | declare | one row per built-in type | A distinct type of each type it can hold |
| [declare-past.cases.toml](declare-past.cases.toml) | declare | 6 rows | Types it can't hold |
| [convert.cases.toml](convert.cases.toml) | convert | 7 rows | `.value`, text, a template, in lists and dicts, sorted |
| [convert-json.cases.toml](convert-json.cases.toml) | convert | 5 rows | JSON, written and read back |
| [ops.cases.toml](ops.cases.toml) | ops | one row per whole-number type | `==` and `!=` |
| [ops-other-types.cases.toml](ops-other-types.cases.toml) | ops | 5 rows | `==` and `!=` for text, `Char`, `Bool`, `Decimal`, `BigInt` |
| [ops-order.cases.toml](ops-order.cases.toml) | ops | one row per built-in type | The order of the value it holds |
| [ops-past.cases.toml](ops-past.cases.toml) | ops | 6 rows | No arithmetic, no mixing, no held methods |
| [value/](value/README.md) | item | 13 cases | `distinct.value`: the value it holds |

Covered by conformance, not repeated: [distinct-types-hold-a-value](../../conformance/02-types/distinct-types-hold-a-value.kav), [distinct-types-are-not-mixed](../../conformance/02-types/distinct-types-are-not-mixed.kav), [distinct-types-have-no-arithmetic](../../conformance/02-types/distinct-types-have-no-arithmetic.kav), [distinct-types-are-not-summed](../../conformance/02-types/distinct-types-are-not-summed.kav), [distinct-types-have-no-methods-yet](../../conformance/02-types/distinct-types-have-no-methods-yet.kav), [distinct-types-hold-built-in-values](../../conformance/02-types/distinct-types-hold-built-in-values.kav).
