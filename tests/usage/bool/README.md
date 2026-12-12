# bool

`true` or `false`: the `Bool` type ([2.1](../../../docs/spec/02-types/01-built-in-types.md)), its literals ([1.7](../../../docs/spec/01-basics/07-literals.md)), and `and`, `or`, `not`, `==` and its order ([1.8](../../../docs/spec/01-basics/08-operators.md)). `Bool` has no methods, so this group has only dimension tables. Reading a `Bool` from text is in [string/convert-parse.cases.toml](../string/convert-parse.cases.toml). Conformance has `&` and `|` refused ([bit-operators-on-bools-name-and-or-not](../../conformance/02-types/bit-operators-on-bools-name-and-or-not.kav)) and `Bool(text)` ([text-to-bool-reads-only-true-or-false](../../conformance/02-types/text-to-bool-reads-only-true-or-false.kav)).

## Dimensions

| File | Dimension | Check |
|---|---|---|
| [convert.cases.toml](convert.cases.toml) | convert | positive, 4 rows |
| [declare-refused.cases.toml](declare-refused.cases.toml) | declare | negative, 3 rows |
| [declare.matrix.toml](declare.matrix.toml) | declare | positive, matrix |
| [limits.cases.toml](limits.cases.toml) | limits | positive, 5 rows |
| [literals.cases.toml](literals.cases.toml) | literals | positive, 2 rows |
| [ops-refused.cases.toml](ops-refused.cases.toml) | ops | negative, 3 rows |
| [ops-short-circuit.cases.toml](ops-short-circuit.cases.toml) | ops | positive, 2 rows |
| [ops.cases.toml](ops.cases.toml) | ops | positive, 9 rows |

## Combinations

| File | Category | Check | About |
|---|---|---|---|
| [mix-with-features.cases.toml](mix-with-features.cases.toml) | mix | positive, 12 rows | `and` guarding an index, record fields with `count`, `all` and `any`, dict values in `for` with `if`, a tuple in `match`, a flag in `while`, a generic `BitAnd` bound, tasks, an error function, an optional field with `??`, examples, a test block, a lambda's copy |
