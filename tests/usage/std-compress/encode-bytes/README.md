# std.compress.encode_bytes

`compress.encode_bytes(data: Bytes, format: Int, level: Int) -> Bytes`: what `encode` is built on, with the format as its number (`Gzip` 0, `Deflate` 1, `Zstd` 2, `Brotli` 3, `Lz4` 4) and every argument given. A format number outside 0 to 4 breaks its `require`. Spec [14.21](../../../../docs/spec/14-standard-library/21-compress.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-the-format-as-a-number](basic-the-format-as-a-number.kav) | basic | positive | zstd as 2 |
| [forms-named-arguments.cases.toml](../forms-named-arguments.cases.toml) | forms | positive, 1 row | by position and by name, `data:`, `format:`, `level:`: row `encode_bytes` |
| n/a | layout | | made by the tool from other cases |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 3 rows | literals, expressions, every argument from a method call |
| n/a | types | | takes `Bytes` and two `Int`s, gives `Bytes` |
| [nest-in-a-comparison.cases.toml](../nest-in-a-comparison.cases.toml) | nest | positive, 1 row | its result read by `decode` inside `==`: row `encode_bytes` |
| [chain-to-list-then-index](chain-to-list-then-index.kav) | chain | positive | `.to_list()[0]` is gzip's first magic byte |
| [places-in-a-spawned-task.cases.toml](../places-in-a-spawned-task.cases.toml) | places | positive, 1 row | the call a spawned task runs: row `encode_bytes` |
| [mix-format-numbers-from-a-dict](mix-format-numbers-from-a-dict.kav) | mix | positive | format numbers from a dict, in a `for` loop |
| [edges.matrix.toml](edges.matrix.toml) | edges | positive, matrix | every format number at its highest or lowest level, by no bytes, one zero byte and every byte value |
| [misuse-the-level-left-out](misuse-the-level-left-out.kav) | misuse | negative | the level left out |
| [fails-a-format-past-four](fails-a-format-past-four.kav) | fails | failure | format 5, worked out while running: a contract panic |
| [recipes-a-format-byte-in-a-header](recipes-a-format-byte-in-a-header.kav) | recipes | positive | a file that names its format by number |
| [recipes-rows-with-a-format-column](recipes-rows-with-a-format-column.kav) | recipes | positive | a row whose format number doesn't match its data |
| [recipes-a-packet-with-its-length](recipes-a-packet-with-its-length.kav) | recipes | positive | a format byte and the original length in front of the data |
| [stages-a-known-format-past-four](stages-a-known-format-past-four.kav) | stages | negative | format 5 written in the code is a compile error |

Every format number: conformance [compress-format-numbers-run-underneath](../../../conformance/14-standard-library/compress-format-numbers-run-underneath.kav).
