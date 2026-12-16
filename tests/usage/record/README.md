# record

Records people declare with `type Name { field: Type … }` (spec [2.4](../../../docs/spec/02-types/04-records.md)), their methods ([2.5](../../../docs/spec/02-types/05-methods.md)), anonymous records ([2.14](../../../docs/spec/02-types/14-anonymous-records.md)) and the types made from them with `without`, `only` and `partial` ([2.24](../../../docs/spec/02-types/24-types-made-from-types.md)). Field types must be written ([2.10](../../../docs/spec/02-types/10-where-types-must-be-written.md)); that rule is covered by conformance ([record-field-types-required](../../conformance/02-types/record-field-types-required.kav), [parameter-types-required](../../conformance/02-types/parameter-types-required.kav), [a-value-return-needs-an-arrow](../../conformance/02-types/a-value-return-needs-an-arrow.kav), [lambda-and-local-types-are-inferred](../../conformance/02-types/lambda-and-local-types-are-inferred.kav)). Secret fields ([2.11](../../../docs/spec/02-types/11-secret-fields.md)) are in [syntax/secret](../syntax/secret/README.md). A record has no order: `<` on two records is the conformance test [records-have-no-order](../../conformance/01-basics/records-have-no-order.kav), linked, not copied.

| Item or file | Category or dimension | Cases | About |
|---|---|---|---|
| [field/](field/README.md) | item | 15 | `record.field`: reading and setting a field (2.4) |
| [methods/](methods/README.md) | item | 13 | `record.methods`: methods, type functions, `extend` (2.5) |
| [with/](with/README.md) | item | 16 | `with`: a copy with fields changed (2.4) |
| [anonymous/](anonymous/README.md) | item | 15 | `anonymous-record` (2.14) |
| [without/](without/README.md) | item | 18 | `without`, and `r.without(…)` (2.24) |
| [only/](only/README.md) | item | 12 | `only`, and `r.only(…)` (2.24) |
| [partial/](partial/README.md) | item | 13 | `partial` (2.24) |
| [has/](has/README.md) | item | 12 | `partial.has` (2.24) |
| [columns/](columns/README.md) | item | 20 | `record.columns`: a type that implements `Columns`, kept field by field in lists (2.26) |
| [json-names/](json-names/README.md) | item | 24 | `record.json_names`: `as "type"` and `json camel` (2.12) |
| [declare.cases.toml](declare.cases.toml) | declare | positive, 25 rows | A field of each built-in type, from [values.toml](../values.toml) |
| [declare-fields.cases.toml](declare-fields.cases.toml) | declare | positive, 12 rows | Defaults, fields that may be left out, collection, tuple, anonymous and union fields |
| [declare-numbers.cases.toml](declare-numbers.cases.toml) | declare | positive, 8 rows | A record type that takes numbers (2.9): named in any order, 1 by 1, 0 wide, from the variable's type, from a constant, a default |
| [declare-numbers-past.cases.toml](declare-numbers-past.cases.toml) | declare | negative, 4 rows | Other numbers are another type; literals that don't fit the numbers |
| [declare-past.cases.toml](declare-past.cases.toml) | declare | negative, 7 rows | A field given a value of another type |
| [declare-empty](declare-empty.kav) | declare | positive | A record may have no fields: it is made with empty brackets and prints as its name alone |
| [declare-layout.matrix.toml](declare-layout.matrix.toml) | declare | positive, pairwise | Fields on lines, blank lines, comments and doc comments between them, braces on a field's line; every type; 1, 2 and 6 fields (1.1) |
| [declare-layout-edges.matrix.toml](declare-layout-edges.matrix.toml) | declare | positive, pairwise | Every whole-number and sized type's smallest, largest and typical value, in each way to write the field and the value |
| [declare-layout-defaults.matrix.toml](declare-layout-defaults.matrix.toml) | declare | positive, pairwise | A default after `=` on the same line, on the next line, after comments; left out and given |
| [declare-layout-breaks.matrix.toml](declare-layout-breaks.matrix.toml) | declare | negative, pairwise | A default whose `=` starts the next line: refused in braces (1.1) |
| [declare-layout-empty.cases.toml](declare-layout-empty.cases.toml) | declare | positive, 7 rows | No fields: braces with a space, over lines, with a comment; made over lines |
| [declare-layout-generic.matrix.toml](declare-layout-generic.matrix.toml) | declare | positive, pairwise | `type Pair<A, B>` and `Pair<T, U>` broken after the comma, with comments; every type |
| [declare-layout-bounds.matrix.toml](declare-layout-bounds.matrix.toml) | declare | positive, pairwise | `<A: Number, B: Number>` broken after the comma, with comments; 13 number types at an edge |
| [declare-numbers-by-name.cases.toml](declare-numbers-by-name.cases.toml) | declare | negative, 3 rows | a type's numbers with no names, or missing |
| [declare-numbers-from-a-function](declare-numbers-from-a-function.kav) | declare | positive | a function over a grid of any size |
| [literals.cases.toml](literals.cases.toml) | literals | positive, 7 rows | Ways to write a record value |
| [literals-layout.matrix.toml](literals-layout.matrix.toml) | literals | positive, pairwise | Made on one line, a field a line with and without a last comma, the value after its `:` on the next line, comments, blank lines; every type; 1, 2 and 6 fields |
| [convert.cases.toml](convert.cases.toml) | convert | positive, 6 rows | To text, a template and JSON |
| [convert-json-made-types.cases.toml](convert-json-made-types.cases.toml) | convert | positive, 5 rows | From JSON into `only`, `without` and `partial` types: the fields left out are skipped |
| [ops.cases.toml](ops.cases.toml) | ops | positive, 7 rows | `==` and `!=`, field by field |
| [ops-past.cases.toml](ops-past.cases.toml) | ops | negative, 3 rows | No order or arithmetic without an operator interface |
| [limits-many-fields](limits-many-fields.kav) | limits | positive | A record of 26 fields |
| [limits-deep-nesting](limits-deep-nesting.kav) | limits | positive | Records five deep, and a list of lists of lists |
| [limits-long-text-field](limits-long-text-field.kav) | limits | positive | A text field of a million characters |

All of 2.24 is built, and anonymous records print their fields in the order written (2.14). Not built yet ([to-do](../../../docs/vision/todo.md)): an empty `partial` value written `()`, and, in native code, JSON decoding of a form of a declared union that refuses a left-out variant. No case here uses those.
