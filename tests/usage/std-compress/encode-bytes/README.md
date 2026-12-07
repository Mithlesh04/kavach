# std.compress.encode_bytes

`compress.encode_bytes(data: Bytes, format: Int, level: Int) -> Bytes`: what `encode` is built on, with the format as its number (`Gzip` 0, `Deflate` 1, `Zstd` 2, `Brotli` 3, `Lz4` 4) and every argument given. Spec [14.21](../../../../docs/spec/14-standard-library/21-compress.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-the-format-as-a-number](basic-the-format-as-a-number.kav) | basic | positive | zstd as 2 |
| n/a | layout | | made by the tool from other cases |
| n/a | types | | takes `Bytes` and two `Int`s, gives `Bytes` |
| [misuse-the-level-left-out](misuse-the-level-left-out.kav) | misuse | negative | the level left out |
| [recipes-a-format-byte-in-a-header](recipes-a-format-byte-in-a-header.kav) | recipes | positive | a file that names its format by number |
| n/a | stages | | no `require` and no sized result: the result is the same whether its values are known while compiling or worked out while running |

Not covered yet: forms, inputs, nest, chain, places, mix, edges, fails (the spec doesn't say what a format number outside 0 to 4 or a level outside the range does). Every format number: conformance [compress-format-numbers-run-underneath](../../../conformance/14-standard-library/compress-format-numbers-run-underneath.kav).
