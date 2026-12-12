# optional

Optional types `T?`: a value or `none` (spec [2.7](../../../docs/spec/02-types/07-optionals.md)). How they print is in [1.11](../../../docs/spec/01-basics/11-how-values-are-printed.md), and `match` on them in [4.3](../../../docs/spec/04-control-flow.md#43-match). `?.` and `??` are operators, in [operators/optional-chain](../operators/optional-chain/README.md) and [operators/default](../operators/default/README.md); `if let` is a statement, in [syntax/if-let](../syntax/if-let/README.md).

| Item or file | Category or dimension | Cases | About |
|---|---|---|---|
| [limits.cases.toml](limits.cases.toml) | limits | 18 rows, from values.toml | A `T??` is a `T?` |
| [literals.cases.toml](literals.cases.toml) | literals | 4 rows | `if`, `match` and `return` that give an optional |
| [declare.matrix.toml](declare.matrix.toml) | declare | matrix (pairwise) | Every built-in type, `Bytes` and the sized types of values.toml, as a local, a parameter and a field, holding a value or `none` |
| [convert.cases.toml](convert.cases.toml) | convert | 6 rows | To text, a template, a default, a list, a tuple |
| [convert-json.cases.toml](convert-json.cases.toml) | convert | 3 rows | To JSON, `none` as `null` |
| [convert-past.cases.toml](convert-past.cases.toml) | convert | 18 rows, from values.toml | Refused: a `T?` where a `T` goes |
| [ops.cases.toml](ops.cases.toml) | ops | 9 rows | `==` and `!=` with `none` and values |
| [ops-past.cases.toml](ops-past.cases.toml) | ops | 3 rows | Refused: no order, arithmetic or sort |
| [mix-with-features.cases.toml](mix-with-features.cases.toml) | mix | positive, 14 rows | Int, Float, String, Char, Bool, Decimal, list, record, union, tuple and function optionals through `?.`, `??`, `if let` and `match`, in loops, a generic function, tasks and an example |
| [unwrap/](unwrap/README.md) | `optional.unwrap` | 8 | The value, or a panic on `none` |
| [match/](match/README.md) | `match` on an optional | 6 | A `none` arm and arms for the value |
