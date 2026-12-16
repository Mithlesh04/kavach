# union

Unions people declare: enums, variants with fields, variants that carry a number or text value, and inline unions (`String | Int`). See spec [2.6](../../../docs/spec/02-types/06-unions.md), how they print ([1.11](../../../docs/spec/01-basics/11-how-values-are-printed.md)) and `match` ([4.3](../../../docs/spec/04-control-flow.md#43-match)). `without` and `only` on unions are in [record/without](../record/without/README.md) and [record/only](../record/only/README.md); `is` on a variant or a member is in [operators/is](../operators/is/README.md).

| Item or file | Category or dimension | Cases | About |
|---|---|---|---|
| [limits-many-variants](limits-many-variants.kav) | limits | 1 | An enum of 26 variants: no limit on how many (2.25) |
| [limits-deep-nesting](limits-deep-nesting.kav) | limits | 1 | A variant that holds its own union, nested |
| [literals.cases.toml](literals.cases.toml) | literals | 6 rows | Ways to write a variant's value |
| [literals-one-letter-text.cases.toml](literals-one-letter-text.cases.toml) | literals | 6 rows | `"h"` where `String \| Char` is expected is a String, `'h'` a Char |
| [literals-one-letter-text-past.cases.toml](literals-one-letter-text-past.cases.toml) | literals | 2 rows | Refused: `"h"` where `Char \| Int` is expected |
| [declare.cases.toml](declare.cases.toml) | declare | 12 rows | Enums, fields, defaults, values, named inline unions |
| [declare-inline.cases.toml](declare-inline.cases.toml) | declare | 2 rows | Inline unions written with no declaration |
| [declare-past.cases.toml](declare-past.cases.toml) | declare | 5 rows | Refused: a bare variant, a wrong field type, a value that is no member |
| [declare-layout.matrix.toml](declare-layout.matrix.toml) | declare | pairwise | Enums of 1, 2, 3 and 8 variants, plain or with values, over lines after `=` and `\|`, with comments (1.1) |
| [declare-layout-fields.matrix.toml](declare-layout-fields.matrix.toml) | declare | pairwise | A variant's 1, 2 and 6 fields over lines inside its parentheses, with comments and blank lines; every type |
| [declare-layout-defaults.matrix.toml](declare-layout-defaults.matrix.toml) | declare | pairwise | A variant field's default with `=` on either line: inside parentheses both go on (1.1) |
| [convert.cases.toml](convert.cases.toml) | convert | 4 rows | To text and a template |
| [convert-json.cases.toml](convert-json.cases.toml) | convert | 5 rows | To JSON: names, fields, values |
| [convert-json-fields-left-over.cases.toml](convert-json-fields-left-over.cases.toml) | convert | 8 rows | From JSON into an inline union, with fields no member has |
| [ops.cases.toml](ops.cases.toml) | ops | 6 rows | `==` and `!=` by variant and fields |
| [ops-past.cases.toml](ops-past.cases.toml) | ops | 3 rows | Refused: no order and no arithmetic |
| [all/](all/README.md) | `union.all` | 7 | Every variant of an enum, in written order |
| [name/](name/README.md) | `union.name` | 13 | A variant's name as text |
| [parse/](parse/README.md) | `union.parse` | 16 | The variant with a name, or `none` |
| [value/](value/README.md) | `union.value` | 6 | The number or text a variant carries |
| [from/](from/README.md) | `union.from` | 13 | The variant that carries a value, or `none` |
| [match/](match/README.md) | `match` on a union | 8 | One arm per variant, covering every one |
