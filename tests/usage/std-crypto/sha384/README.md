# std.crypto.sha384

`crypto.sha384(data: Bytes) -> Bytes<len: 48>`: the SHA-384 digest, as channel binding (RFC 5929) needs for a certificate signed with it. Spec [14.19](../../../../docs/spec/14-standard-library/19-crypto.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-sentence](basic-a-sentence.kav) | basic | positive | a known digest |
| [forms-named-argument](forms-named-argument.kav) | forms | positive | `data:` by name |
| n/a | layout | | made by the tool from other cases |
| [inputs-a-certificate-from-a-variable](inputs-a-certificate-from-a-variable.kav) | inputs | positive | a variable and a call |
| [types-a-parameter-of-48-bytes](types-a-parameter-of-48-bytes.kav) | types | positive | passed where `Bytes<len: 48>` is asked for |
| [nest-the-digest-length](nest-the-digest-length.kav) | nest | positive | 48 bytes |
| [chain-the-first-four-bytes](chain-the-first-four-bytes.kav) | chain | positive | then a slice |
| [places-inside-a-lambda](places-inside-a-lambda.kav) | places | positive | in a lambda given to `map` |
| [mix-a-method-of-a-record](mix-a-method-of-a-record.kav) | mix | positive | a record's method |
| [edges-the-length-is-always-48](edges-the-length-is-always-48.kav) | edges | positive | no bytes and a million |
| [misuse-text-for-bytes](misuse-text-for-bytes.kav) | misuse | negative | text is refused |
| n/a | fails | | never fails: any bytes have a digest |
| [recipes-tls-channel-binding](recipes-tls-channel-binding.kav) | recipes | positive | `tls-server-end-point` channel binding data |
| [recipes-subresource-integrity](recipes-subresource-integrity.kav) | recipes | positive | a Subresource Integrity value; a changed script is blocked |
| [recipes-a-digest-for-each-chunk](recipes-a-digest-for-each-chunk.kav) | recipes | positive | short digests of 10-byte chunks find the chunk that differs |
| [stages-an-index-known-while-compiling](stages-an-index-known-while-compiling.kav) | stages | negative | an index written past the end: `always-fails` while compiling |
| [stages-an-index-worked-out-while-running](stages-an-index-worked-out-while-running.kav) | stages | failure | the same index as a parameter: a panic while running |

Empty input, "abc" and two blocks: conformance [crypto-hashes-match-their-standard](../../../conformance/14-standard-library/crypto-hashes-match-their-standard.kav), [crypto-hashes-of-empty-and-long-input](../../../conformance/14-standard-library/crypto-hashes-of-empty-and-long-input.kav).
