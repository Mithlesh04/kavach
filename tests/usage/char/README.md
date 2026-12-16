# char

One Unicode character: the `Char` type ([2.1](../../../docs/spec/02-types/01-built-in-types.md)), its literals and escapes ([1.7](../../../docs/spec/01-basics/07-literals.md)), its order ([1.8](../../../docs/spec/01-basics/08-operators.md)), and the methods that say what kind of character it is ([14.2](../../../docs/spec/14-standard-library/02-built-in-methods.md)). Reading a `Char` from text is in [string/convert-parse.cases.toml](../string/convert-parse.cases.toml). Conformance has the surrogate, negative and past-`0x10FFFF` panics ([02-types](../../conformance/02-types/README.md)), and `'a' + 1` and `c == "a"` refused.

## Dimensions

| File | Dimension | Check |
|---|---|---|
| [convert.cases.toml](convert.cases.toml) | convert | positive, 6 rows |
| [convert-a-string-that-holds-one-letter](convert-a-string-that-holds-one-letter.kav) | convert | positive |
| [declare-refused.cases.toml](declare-refused.cases.toml) | declare | negative, 3 rows |
| [declare.matrix.toml](declare.matrix.toml) | declare | positive, matrix |
| [limits-past.cases.toml](limits-past.cases.toml) | limits | failure, 3 rows |
| [limits.cases.toml](limits.cases.toml) | limits | positive, 7 rows |
| [limits-past-known.cases.toml](limits-past-known.cases.toml) | limits | negative, 3 rows |
| [literals.cases.toml](literals.cases.toml) | literals | positive, 10 rows |
| [literals-unknown-escape](literals-unknown-escape.kav) | literals | negative |
| [literals-one-letter-text.cases.toml](literals-one-letter-text.cases.toml) | literals | positive, 17 rows |
| [literals-one-letter-text-stays-text.cases.toml](literals-one-letter-text-stays-text.cases.toml) | literals | positive, 6 rows |
| [literals-one-letter-text-refused.cases.toml](literals-one-letter-text-refused.cases.toml) | literals | negative, 12 rows |
| [ops-refused.cases.toml](ops-refused.cases.toml) | ops | negative, 2 rows |
| [ops.cases.toml](ops.cases.toml) | ops | positive, 6 rows |
| [ops-one-letter-text.cases.toml](ops-one-letter-text.cases.toml) | ops | positive, 10 rows |
| [ops-one-letter-text-with-an-escape.cases.toml](ops-one-letter-text-with-an-escape.cases.toml) | ops | positive, 6 rows |

## Items

| Item | Positive | Negative | Failure | Files |
|---|---|---|---|---|
| [char.is_alphanumeric](is-alphanumeric/README.md) | 10 | 1 | 0 | 7 |
| [char.is_digit](is-digit/README.md) | 10 | 1 | 0 | 7 |
| [char.is_letter](is-letter/README.md) | 12 | 1 | 0 | 8 |
| [char.is_lower](is-lower/README.md) | 10 | 1 | 0 | 7 |
| [char.is_upper](is-upper/README.md) | 9 | 1 | 0 | 7 |
| [char.is_whitespace](is-whitespace/README.md) | 10 | 1 | 0 | 7 |
