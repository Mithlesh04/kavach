# std.crypto.sha512

`crypto.sha512(data: Bytes) -> Bytes<len: 64>`: the SHA-512 digest. Spec [14.19](../../../../docs/spec/14-standard-library/19-crypto.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-sentence](basic-a-sentence.kav) | basic | positive | a known digest |
| [forms-named-argument](forms-named-argument.kav) | forms | positive | `data:` by name |
| n/a | layout | | made by the tool from other cases |
| [inputs-joined-bytes](inputs-joined-bytes.kav) | inputs | positive | an expression joining bytes |
| [types-a-fixed-length-where-any-goes](types-a-fixed-length-where-any-goes.kav) | types | positive | `Bytes<len: 64>` where `Bytes` is asked for |
| [nest-the-digest-length](nest-the-digest-length.kav) | nest | positive | 64 bytes |
| [chain-the-first-four-bytes](chain-the-first-four-bytes.kav) | chain | positive | then a slice |
| [places-in-a-test-block](places-in-a-test-block.kav) | places | positive | in a `test` block |
| [mix-an-optional-body](mix-an-optional-body.kav) | mix | positive | a missing body with `??` |
| [edges-the-length-is-always-64](edges-the-length-is-always-64.kav) | edges | positive | one byte and a million |
| [misuse-text-for-bytes](misuse-text-for-bytes.kav) | misuse | negative | text is refused |
| n/a | fails | | never fails: any bytes have a digest |
| [recipes-a-short-fingerprint](recipes-a-short-fingerprint.kav) | recipes | positive | a cache key from 8 bytes of the digest |
| [recipes-keep-one-copy-of-each-upload](recipes-keep-one-copy-of-each-upload.kav) | recipes | positive | uploads with the same digest named as copies |
| [recipes-an-etag-for-a-page](recipes-an-etag-for-a-page.kav) | recipes | positive | an ETag from the digest; 304 when the client holds it |
| [stages-an-index-known-while-compiling](stages-an-index-known-while-compiling.kav) | stages | negative | an index written past the end: `always-fails` while compiling |
| [stages-an-index-worked-out-while-running](stages-an-index-worked-out-while-running.kav) | stages | failure | the same index as a parameter: a panic while running |

Empty input, "abc" and two blocks: conformance [crypto-hashes-match-their-standard](../../../conformance/14-standard-library/crypto-hashes-match-their-standard.kav), [crypto-hashes-of-empty-and-long-input](../../../conformance/14-standard-library/crypto-hashes-of-empty-and-long-input.kav).
