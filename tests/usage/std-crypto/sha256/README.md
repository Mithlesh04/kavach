# std.crypto.sha256

`crypto.sha256(data: Bytes) -> Bytes<len: 32>`: the SHA-256 digest (FIPS 180-4), its length in its type. `Bytes` prints in hexadecimal (2.13). Spec [14.19](../../../../docs/spec/14-standard-library/19-crypto.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-sentence](basic-a-sentence.kav) | basic | positive | the digest of a known sentence |
| [forms-named-argument](forms-named-argument.kav) | forms | positive | `data:` by name |
| n/a | layout | | made by the tool from other cases |
| [inputs-text-or-byte-values](inputs-text-or-byte-values.kav) | inputs | positive | text's bytes and bytes written as numbers |
| [types-the-length-is-in-the-type](types-the-length-is-in-the-type.kav) | types | positive | `Bytes<len: 32>` |
| [nest-the-digest-length](nest-the-digest-length.kav) | nest | positive | its length in a message |
| [chain-the-first-four-bytes](chain-the-first-four-bytes.kav) | chain | positive | then a slice |
| [places-a-module-constant](places-a-module-constant.kav) | places | positive | a module constant |
| [mix-find-copies-in-a-loop](mix-find-copies-in-a-loop.kav) | mix | positive | in a `for` loop with a list of digests |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 3 rows | one letter, a million letters |
| [misuse-text-for-bytes](misuse-text-for-bytes.kav) | misuse | negative | text is refused |
| [misuse-the-wrong-length-in-the-type](misuse-the-wrong-length-in-the-type.kav) | misuse | negative | kept as `Bytes<len: 64>` |
| n/a | fails | | never fails: any bytes have a digest |
| [recipes-check-a-download](recipes-check-a-download.kav) | recipes | positive | a download checked against a published digest |
| [recipes-a-content-addressed-store](recipes-a-content-addressed-store.kav) | recipes | positive | content stored under its digest, kept once |
| [recipes-a-merkle-root](recipes-a-merkle-root.kav) | recipes | positive | a Merkle root of four transactions |
| [stages-an-index-known-while-compiling](stages-an-index-known-while-compiling.kav) | stages | negative | an index written past the end: `always-fails` while compiling |
| [stages-an-index-worked-out-while-running](stages-an-index-worked-out-while-running.kav) | stages | failure | the same index as a parameter: a panic while running |

Empty input, "abc" and two blocks: conformance [crypto-hashes-match-their-standard](../../../conformance/14-standard-library/crypto-hashes-match-their-standard.kav), [crypto-hashes-of-empty-and-long-input](../../../conformance/14-standard-library/crypto-hashes-of-empty-and-long-input.kav).
