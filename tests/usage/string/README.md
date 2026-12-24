# string

Text: the `String` type ([2.1](../../../docs/spec/02-types/01-built-in-types.md)), its literals and templates ([1.7](../../../docs/spec/01-basics/07-literals.md)), how it prints ([1.11](../../../docs/spec/01-basics/11-how-values-are-printed.md)), its methods ([14.2](../../../docs/spec/14-standard-library/02-built-in-methods.md)), `bytes()` ([2.13](../../../docs/spec/02-types/13-bytes.md)), views ([2.18](../../../docs/spec/02-types/18-text-views.md)), and indexing and slicing ([2.19](../../../docs/spec/02-types/19-indexing-and-slicing.md)). The dimension tables are at the top of the folder; each method has a folder. `TextBuilder` (2.18) is a group of its own: [text-builder](../text-builder/README.md).

## Dimensions

| File | Dimension | Check |
|---|---|---|
| [convert-parse-fails.cases.toml](convert-parse-fails.cases.toml) | convert | positive, 11 rows: each prints `failed` from its `err` arm |
| [convert-parse.cases.toml](convert-parse.cases.toml) | convert | positive, 12 rows |
| [convert-refused.cases.toml](convert-refused.cases.toml) | convert | negative, 4 rows |
| [convert-bytes.cases.toml](convert-bytes.cases.toml) | convert | warning, rows from values.toml: `String` of `Bytes` is their printed form |
| [convert.cases.toml](convert.cases.toml) | convert | positive, rows from values.toml |
| [declare-refused.cases.toml](declare-refused.cases.toml) | declare | negative, 6 rows |
| [declare.matrix.toml](declare.matrix.toml) | declare | positive, matrix |
| [limits.cases.toml](limits.cases.toml) | limits | positive, 6 rows |
| [literals.cases.toml](literals.cases.toml) | literals | positive, 13 rows |
| [literals-unknown-escape](literals-unknown-escape.kav) | literals | negative |
| [layout-templates.cases.toml](layout-templates.cases.toml) | layout | positive, 7 rows |
| [ops-assign.cases.toml](ops-assign.cases.toml) | ops | positive, 3 rows |
| [ops-refused.cases.toml](ops-refused.cases.toml) | ops | negative, 6 rows |
| [ops.cases.toml](ops.cases.toml) | ops | positive, 11 rows |

## Items

| Item | Positive | Negative | Failure | Files |
|---|---|---|---|---|
| [string.bytes](bytes/README.md) | 9 | 1 | 0 | 7 |
| [string.capitalize](capitalize/README.md) | 10 | 1 | 0 | 7 |
| [string.chars](chars/README.md) | 9 | 1 | 0 | 7 |
| [string.contains](contains/README.md) | 11 | 1 | 0 | 7 |
| [string.count](count/README.md) | 10 | 1 | 0 | 7 |
| [string.ends_with](ends-with/README.md) | 11 | 1 | 0 | 7 |
| [string.index_of](index-of/README.md) | 10 | 1 | 0 | 7 |
| [string.index](index/README.md) | 10 | 2 | 2 | 10 |
| [string.is_blank](is-blank/README.md) | 9 | 1 | 0 | 7 |
| [string.is_empty](is-empty/README.md) | 10 | 1 | 0 | 7 |
| [string.last_index_of](last-index-of/README.md) | 9 | 1 | 0 | 7 |
| [string.len](len/README.md) | 13 | 1 | 0 | 8 |
| [string.lines](lines/README.md) | 10 | 1 | 0 | 8 |
| [string.lower](lower/README.md) | 12 | 1 | 0 | 7 |
| [string.pad_left](pad-left/README.md) | 9 | 1 | 0 | 7 |
| [string.pad_right](pad-right/README.md) | 8 | 1 | 0 | 7 |
| [string.remove_prefix](remove-prefix/README.md) | 9 | 1 | 0 | 7 |
| [string.remove_suffix](remove-suffix/README.md) | 9 | 1 | 0 | 7 |
| [string.repeat](repeat/README.md) | 10 | 1 | 0 | 7 |
| [string.replace](replace/README.md) | 10 | 1 | 0 | 7 |
| [string.slice](slice/README.md) | 13 | 2 | 1 | 9 |
| [string.split](split/README.md) | 12 | 1 | 1 | 10 |
| [string.starts_with](starts-with/README.md) | 11 | 1 | 0 | 7 |
| [string.title](title/README.md) | 10 | 1 | 0 | 7 |
| [string.trim_end](trim-end/README.md) | 9 | 1 | 0 | 7 |
| [string.trim_start](trim-start/README.md) | 9 | 1 | 0 | 7 |
| [string.trim](trim/README.md) | 12 | 1 | 0 | 8 |
| [string.upper](upper/README.md) | 14 | 1 | 0 | 8 |
| [string.view](view/README.md) | 10 | 1 | 0 | 7 |
| [string.words](words/README.md) | 10 | 1 | 0 | 7 |
| [inputs-a-char-for-the-part.cases.toml](inputs-a-char-for-the-part.cases.toml) | inputs | positive, 9 rows | `index_of`, `last_index_of` and `count` given a `Char` |
| [inputs-one-letter-text-for-a-char.cases.toml](inputs-one-letter-text-for-a-char.cases.toml) | inputs | positive, 3 rows | text of one letter as the fill of `pad_left` and `pad_right` |
