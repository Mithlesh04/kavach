# std.compress.decode_bytes

`compress.decode_bytes(data: Bytes, format: Int, most: Int) -> Bytes ! CompressError`: what `decode` is built on, with the format as its number (`Gzip` 0 to `Lz4` 4) and every argument given. Spec [14.21](../../../../docs/spec/14-standard-library/21-compress.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-the-format-as-a-number](basic-the-format-as-a-number.kav) | basic | positive | gzip as 0 |
| [forms-named-arguments.cases.toml](../forms-named-arguments.cases.toml) | forms | positive, 1 row | by position and by name, `data:`, `format:`, `most:`: row `decode_bytes` |
| n/a | layout | | made by the tool from other cases |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 3 rows | literals, `most` from `len`, expressions |
| n/a | types | | takes `Bytes` and two `Int`s, gives `Bytes` |
| [nest-in-a-comparison.cases.toml](../nest-in-a-comparison.cases.toml) | nest | positive, 1 row | inside `==`, `most` from `len`: row `decode_bytes` |
| [chain-text-then-upper](chain-text-then-upper.kav) | chain | positive | `.text()?.upper()` |
| [places-in-a-spawned-task.cases.toml](../places-in-a-spawned-task.cases.toml) | places | positive, 1 row | the call a spawned task runs: row `decode_bytes` |
| [mix-match-on-the-error](mix-match-on-the-error.kav) | mix | positive | `catch` with a `match` on `TooLarge` and `Corrupt` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | no bytes with a most of 0, most exactly the length, one byte, text past ASCII |
| [misuse-most-left-out](misuse-most-left-out.kav) | misuse | negative | `most` left out |
| [fails-data-in-another-format](fails-data-in-another-format.kav) | fails | failure | `Corrupt` |
| [fails-a-format-past-four](fails-a-format-past-four.kav) | fails | failure | a format number past 4 worked out while running breaks the contract |
| [recipes-unpack-by-the-format-byte](recipes-unpack-by-the-format-byte.kav) | recipes | positive | records unpacked by their format's number |
| [recipes-a-restore-with-a-size-cap](recipes-a-restore-with-a-size-cap.kav) | recipes | positive | a backup past the memory cap refused with TooLarge |
| [recipes-sections-of-a-save-file](recipes-sections-of-a-save-file.kav) | recipes | positive | sections of a save file read in a while loop |
| [stages-a-known-format-past-four](stages-a-known-format-past-four.kav) | stages | negative | format 5 written in the code is a compile error |

Every format number: conformance [compress-format-numbers-run-underneath](../../../conformance/14-standard-library/compress-format-numbers-run-underneath.kav).
