# frozen

`Frozen<T>`: a value whose fields and items never change, made with `x.freeze()` and opened with `f.unfreeze()`; `Frozen<T, K>` is sealed with a key. It reads, prints, compares and encodes to JSON as its `T`. See spec [2.20](../../../docs/spec/02-types/20-frozen-values.md).

| Item or file | Category or dimension | Cases | About |
|---|---|---|---|
| n/a | limits | | A frozen value holds what its `T` holds |
| n/a | literals | | A frozen value has no literal: it is made by `freeze()` or a typed `const` |
| [declare.cases.toml](declare.cases.toml) | declare | 8 rows | `Frozen<T>` written for lists, dicts, tuples, records, text, numbers |
| [convert.cases.toml](convert.cases.toml) | convert | 6 rows | To text, a template, a plain copy, sorted and mapped lists, a tuple |
| [convert-json.cases.toml](convert-json.cases.toml) | convert | 5 rows | To JSON as its value |
| [ops.cases.toml](ops.cases.toml) | ops | 9 rows | Reading: `==`, order, length, items, slices, methods |
| [ops-joined.cases.toml](ops-joined.cases.toml) | ops | 10 rows | `union`, `intersection`, `difference` and `merge`: frozen or plain as the one they are called on |
| [ops-past.cases.toml](ops-past.cases.toml) | ops | 6 rows | Changes refused on lists and dicts |
| [ops-joined-past.cases.toml](ops-joined-past.cases.toml) | ops | 4 rows | A change refused on what a frozen set or dict gives when joined with a plain one |
| [freeze/](freeze/README.md) | item | 11 cases | `freeze`: make a frozen value |
| [unfreeze/](unfreeze/README.md) | item | 11 cases | `unfreeze`: a copy that can change |

Covered by conformance, not repeated: [a-frozen-value-prints-as-its-value](../../conformance/02-types/a-frozen-value-prints-as-its-value.kav), [a-sealed-value-encodes-to-json-as-its-value](../../conformance/02-types/a-sealed-value-encodes-to-json-as-its-value.kav), [a-sealed-value-compares-as-its-value](../../conformance/02-types/a-sealed-value-compares-as-its-value.kav), [a-frozen-value-cant-take-op-assign](../../conformance/02-types/a-frozen-value-cant-take-op-assign.kav).
