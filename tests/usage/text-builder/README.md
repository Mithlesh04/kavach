# text-builder

Text being made, changed in place: the `TextBuilder` type ([2.18](../../../docs/spec/02-types/18-text-views.md)). `TextBuilder()` is empty, `TextBuilder(text)` starts with a `String` or a `StrView`, and `TextBuilder.capacity(n)` has room for `n` bytes. A builder changes in place, so it is a `let`. Its views are in [string/view](../string/view/README.md). Conformance has a `const` builder refused, a number given to `push` refused, a `start` after an `end` panicking, and a copy or view keeping its text ([02-types](../../conformance/02-types/README.md)).

## Dimensions

| File | Dimension | Check |
|---|---|---|
| [declare-refused.cases.toml](declare-refused.cases.toml) | declare | negative, 2 rows |
| [declare.matrix.toml](declare.matrix.toml) | declare | positive, matrix |
| n/a | limits | No limit but memory (2.25); the `len` and `push` edges tables cover empty text |
| n/a | literals | A builder has no literal: it is made by `TextBuilder(…)` |
| n/a | convert | 2.18 doesn't say how a builder prints or what `String(b)` gives; `to_string` copies its text out |
| n/a | ops | 2.18 gives a builder no operators: compare or join its `to_string()` |

## Items

| Item | Positive | Negative | Failure | Files |
|---|---|---|---|---|
| [text-builder.capacity](capacity/README.md) | 4 | 1 | 0 | 5 |
| [text-builder.clear](clear/README.md) | 5 | 1 | 0 | 5 |
| [text-builder.insert](insert/README.md) | 8 | 1 | 0 | 5 |
| [text-builder.is_empty](is-empty/README.md) | 7 | 1 | 0 | 5 |
| [text-builder.len](len/README.md) | 7 | 1 | 0 | 5 |
| [text-builder.push_char](push-char/README.md) | 7 | 1 | 0 | 5 |
| [text-builder.push](push/README.md) | 9 | 1 | 0 | 6 |
| [text-builder.remove](remove/README.md) | 7 | 1 | 0 | 5 |
| [text-builder.replace](replace/README.md) | 8 | 1 | 0 | 5 |
| [text-builder.to_string](to-string/README.md) | 4 | 1 | 0 | 5 |
| [text-builder.view](view/README.md) | 4 | 1 | 0 | 5 |
