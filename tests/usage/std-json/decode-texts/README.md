# std.json.decode_texts

`json.decode_texts<T>(names, texts) -> T ! JsonError`: a record `T` read from one text for each field, as a CSV row, a form or a query string has them, with no `Json` in between. Each text is read as its field's type reads text (2.1), strictly; a `none` text is `none` for an optional field; a field not named takes its default; invariants are checked. Lists of different lengths are a panic. Spec [2.12](../../../../docs/spec/02-types/12-json.md#stdjson).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-csv-row](basic-a-csv-row.kav) | basic | positive | a record from the cells of a CSV row |
| n/a | forms | | one form, with no named arguments |
| n/a | layout | | two list arguments; line breaks change nothing |
| [inputs-header-and-cells](inputs-header-and-cells.kav) | inputs | positive | names split from a header, texts from a variable holding `none` |
| [types.cases.toml](types.cases.toml) | types | positive, 9 rows | each field type read from text |
| [nest-in-a-template](nest-in-a-template.kav) | nest | positive | its fields read inside a template |
| [chain-and-write-back](chain-and-write-back.kav) | chain | positive | written back with `encode_texts`, giving the same cells |
| [places-in-a-loop](places-in-a-loop.kav) | places | positive | in a for loop, one line at a time |
| [mix-default-and-invariant](mix-default-and-invariant.kav) | mix | positive | a default for a field not named, and an invariant checked |
| [mix-sizes-counted-in-a-dict.cases.toml](mix-sizes-counted-in-a-dict.cases.toml) | mix | positive, 4 rows | split lines, a closure, `continue` from `catch`, a guarded `match` counting in a dict |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | an empty text, another order, `NaN`, `-0.0`, Unicode |
| [misuse-without-try](misuse-without-try.kav) | misuse | negative | its error must be handled |
| [fails-text-that-is-not-a-number](fails-text-that-is-not-a-number.kav) | fails | failure | `1,50` is not a number |
| [conformance: json-decode-texts-reads-each-field-by-its-type](../../../conformance/02-types/json-decode-texts-reads-each-field-by-its-type.kav) | fails | conformance | spaces, `yes` for a `Bool`, a broken invariant |
| [recipes-read-a-csv-file-text](recipes-read-a-csv-file-text.kav) | recipes | positive | the lines of a CSV text with a header, empty cells as `none` |
| [recipes-read-a-query-string](recipes-read-a-query-string.kav) | recipes | positive | a query string read into a record |
| [recipes-form-with-a-bad-number](recipes-form-with-a-bad-number.kav) | recipes | positive | a form read, or the fields to fix named |
| n/a | stages | | only `T` is checked while compiling; the texts are read while running, whether written in the code or not |
