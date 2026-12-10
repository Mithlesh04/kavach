# std.compress.decode

`compress.decode(data: Bytes, format: Format, most: Int = 64_000_000) -> Bytes ! CompressError`: the bytes `data` holds in `format`, at most `most` of them. Past `most` it fails with `TooLarge(most)`, and a negative `most` breaks `require most >= 0`; data not in the format, or cut short, fails with `Corrupt(reason)`. Spec [14.21](../../../../docs/spec/14-standard-library/21-compress.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-zstd-and-back](basic-zstd-and-back.kav) | basic | positive | zstd, then back |
| [forms-named-arguments](forms-named-arguments.kav) | forms | positive | every argument by name |
| n/a | layout | | made by the tool from other cases |
| [inputs-most-and-a-format-variable](inputs-most-and-a-format-variable.kav) | inputs | positive | a format variable, `most` from a constant |
| n/a | types | | takes `Bytes`, a `Format` and an `Int`, gives `Bytes` |
| [nest-in-interpolation](nest-in-interpolation.kav) | nest | positive | inside a message |
| [chain-decode-then-split](chain-decode-then-split.kav) | chain | positive | `text`, then `lines` |
| [places-in-a-test-block](places-in-a-test-block.kav) | places | positive | with `try` in a `test` block |
| [mix-match-the-error-to-a-status](mix-match-the-error-to-a-status.kav) | mix | positive | `catch` and `match` to an HTTP status |
| [mix-through-a-file.cases.toml](mix-through-a-file.cases.toml) | mix | positive, 5 rows | each format written to a file, read back and decoded |
| [mix-with-features.cases.toml](mix-with-features.cases.toml) | mix | positive, 8 rows | a `for` with `continue`, raising `most` in a loop, `try` in a function with `require`, `if let`, a lambda, tuples into a dict, a union's payload, an `example` |
| [edges-most-of-zero](edges-most-of-zero.kav) | edges | positive | empty data with `most: 0` |
| [misuse-without-try](misuse-without-try.kav) | misuse | negative | the error left unhandled |
| [fails.cases.toml](fails.cases.toml) | fails | failure, 4 rows | one format read as another |
| [fails-a-negative-most](fails-a-negative-most.kav) | fails | failure | a negative `most:` worked out while running panics |
| [recipes-read-a-request-body](recipes-read-a-request-body.kav) | recipes | positive | a gzip request body, at most 1 MB |
| [recipes-a-body-in-a-json-envelope](recipes-a-body-in-a-json-envelope.kav) | recipes | positive | a compressed body as base64 inside JSON, by its encoding name |
| [recipes-a-log-written-in-parts](recipes-a-log-written-in-parts.kav) | recipes | positive | gzip members read as one; a copy cut short is corrupt |
| [stages-a-known-negative-most](stages-a-known-negative-most.kav) | stages | negative | `most: -1` written in the code is a compile error |

`most` reached, data cut short or empty, and gzip members: conformance [compress-decoding-stops-at-most](../../../conformance/14-standard-library/compress-decoding-stops-at-most.kav), [compress-decoding-stops-at-64-mb-by-default](../../../conformance/14-standard-library/compress-decoding-stops-at-64-mb-by-default.kav), [compress-cut-short-data-is-corrupt](../../../conformance/14-standard-library/compress-cut-short-data-is-corrupt.kav), [compress-gzip-members-decode-as-one](../../../conformance/14-standard-library/compress-gzip-members-decode-as-one.kav).
