# std.compress.encode_bytes

`compress.encode_bytes(data: Bytes, format: Int, level: Int) -> Bytes`: what `encode` is built on, with the format as its number (`Gzip` 0, `Deflate` 1, `Zstd` 2, `Brotli` 3, `Lz4` 4) and every argument given. A format number outside 0 to 4 breaks its `require`. Spec [14.21](../../../../docs/spec/14-standard-library/21-compress.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-the-format-as-a-number](basic-the-format-as-a-number.kav) | basic | positive | zstd as 2 |
| n/a | layout | | made by the tool from other cases |
| n/a | types | | takes `Bytes` and two `Int`s, gives `Bytes` |
| [misuse-the-level-left-out](misuse-the-level-left-out.kav) | misuse | negative | the level left out |
| [fails-a-format-past-four](fails-a-format-past-four.kav) | fails | failure | format 5, worked out while running: a contract panic |
| [recipes-a-format-byte-in-a-header](recipes-a-format-byte-in-a-header.kav) | recipes | positive | a file that names its format by number |
| [stages-a-known-format-past-four](stages-a-known-format-past-four.kav) | stages | negative | format 5 written in the code is a compile error |

Not covered yet: forms, inputs, nest, chain, places, mix, edges (the spec doesn't say what a level outside the range does here). Every format number: conformance [compress-format-numbers-run-underneath](../../../conformance/14-standard-library/compress-format-numbers-run-underneath.kav).
