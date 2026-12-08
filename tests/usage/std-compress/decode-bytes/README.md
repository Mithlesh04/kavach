# std.compress.decode_bytes

`compress.decode_bytes(data: Bytes, format: Int, most: Int) -> Bytes ! CompressError`: what `decode` is built on, with the format as its number (`Gzip` 0 to `Lz4` 4) and every argument given. Spec [14.21](../../../../docs/spec/14-standard-library/21-compress.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-the-format-as-a-number](basic-the-format-as-a-number.kav) | basic | positive | gzip as 0 |
| n/a | layout | | made by the tool from other cases |
| n/a | types | | takes `Bytes` and two `Int`s, gives `Bytes` |
| [misuse-most-left-out](misuse-most-left-out.kav) | misuse | negative | `most` left out |
| [fails-data-in-another-format](fails-data-in-another-format.kav) | fails | failure | `Corrupt` |
| [fails-a-format-past-four](fails-a-format-past-four.kav) | fails | failure | a format number past 4 worked out while running breaks the contract |
| [recipes-unpack-by-the-format-byte](recipes-unpack-by-the-format-byte.kav) | recipes | positive | records unpacked by their format's number |
| [stages-a-known-format-past-four](stages-a-known-format-past-four.kav) | stages | negative | format 5 written in the code is a compile error |

Not covered yet: forms, inputs, nest, chain, places, mix, edges. Every format number: conformance [compress-format-numbers-run-underneath](../../../conformance/14-standard-library/compress-format-numbers-run-underneath.kav).
