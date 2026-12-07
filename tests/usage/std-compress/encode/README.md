# std.compress.encode

`compress.encode(data: Bytes, format: Format, level: Int? = none) -> Bytes`: `data` compressed in `format` at `level`, or the format's usual level. A level outside the format's range breaks `require level_fits(format, level)`, a panic. Spec [14.21](../../../../docs/spec/14-standard-library/21-compress.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-gzip-and-back](basic-gzip-and-back.kav) | basic | positive | gzip, then back |
| [forms-named-arguments](forms-named-arguments.kav) | forms | positive | every argument by name |
| n/a | layout | | made by the tool from other cases |
| [inputs-level-and-format-from-names](inputs-level-and-format-from-names.kav) | inputs | positive | a format from a name, a level from a variable or `none` |
| [types-an-optional-level](types-an-optional-level.kav) | types | positive | an `Int?` level |
| [nest-in-a-comparison](nest-in-a-comparison.kav) | nest | positive | smaller than the data |
| [chain-encode-decode-text](chain-encode-decode-text.kav) | chain | positive | encode, decode, `text` |
| [places-a-module-constant](places-a-module-constant.kav) | places | positive | a module constant |
| [mix-a-level-from-a-match](mix-a-level-from-a-match.kav) | mix | positive | the level from a `match` on the format |
| [edges.matrix.toml](edges.matrix.toml) | edges | positive, full | every format × no bytes, one byte, every byte value |
| [misuse-the-format-as-text](misuse-the-format-as-text.kav) | misuse | negative | a format's name as text |
| [fails.cases.toml](fails.cases.toml) | fails | failure, 5 rows | levels outside each range |
| [recipes-compress-only-when-it-pays](recipes-compress-only-when-it-pays.kav) | recipes | positive | small answers sent as they are |
| n/a | stages | | its `require level_fits(format, level)` compares through a call, not a parameter with a number, so 7.7 doesn't apply: a known bad level panics as a worked-out one does (conformance [compress-levels-outside-the-range-panic](../../../conformance/14-standard-library/compress-levels-outside-the-range-panic.kav)) |

Every level of every format, and gzip level 12: conformance [compress-every-level-gives-back-the-data](../../../conformance/14-standard-library/compress-every-level-gives-back-the-data.kav), [compress-levels-outside-the-range-panic](../../../conformance/14-standard-library/compress-levels-outside-the-range-panic.kav).
