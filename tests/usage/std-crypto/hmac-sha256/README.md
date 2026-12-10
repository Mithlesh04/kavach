# std.crypto.hmac_sha256

`crypto.hmac_sha256(key: Bytes, data: Bytes) -> Bytes<len: 32>`: HMAC-SHA-256 of `data` with `key`. Check a value received with `crypto.equal`. Spec [14.19](../../../../docs/spec/14-standard-library/19-crypto.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-signed-message](basic-a-signed-message.kav) | basic | positive | a known value |
| [forms-named-arguments](forms-named-arguments.kav) | forms | positive | `key:` and `data:` by name |
| n/a | layout | | made by the tool from other cases |
| [inputs-key-and-data-from-names](inputs-key-and-data-from-names.kav) | inputs | positive | variables; another key |
| [types-a-digest-as-the-key](types-a-digest-as-the-key.kav) | types | positive | a `Bytes<len: 32>` key, a `Bytes<len: 32>` result |
| [nest-inside-equal](nest-inside-equal.kav) | nest | positive | inside `crypto.equal` |
| [chain-the-length](chain-the-length.kav) | chain | positive | slice, then `len` |
| [places-inside-a-filter-lambda](places-inside-a-filter-lambda.kav) | places | positive | in the lambda of `filter` |
| [mix-a-record-of-a-signed-request](mix-a-record-of-a-signed-request.kav) | mix | positive | a record and its method |
| [edges-empty-key-and-data](edges-empty-key-and-data.kav) | edges | positive | both empty |
| [misuse-text-for-the-key](misuse-text-for-the-key.kav) | misuse | negative | a text key |
| n/a | fails | | never fails: any key and data have an HMAC |
| [recipes-check-a-webhook](recipes-check-a-webhook.kav) | recipes | positive | a webhook receiver |
| [recipes-a-timestamped-webhook](recipes-a-timestamped-webhook.kav) | recipes | positive | a webhook with a time and an HMAC; old, forged and unreadable refused |
| [recipes-a-signed-download-link](recipes-a-signed-download-link.kav) | recipes | positive | a download link with its expiry signed |
| [stages-an-index-known-while-compiling](stages-an-index-known-while-compiling.kav) | stages | negative | an index written past the end: `always-fails` while compiling |
| [stages-an-index-worked-out-while-running](stages-an-index-worked-out-while-running.kav) | stages | failure | the same index as a parameter: a panic while running |

RFC 4231's vectors: conformance [crypto-hmac-sha256-matches-rfc-4231](../../../conformance/14-standard-library/crypto-hmac-sha256-matches-rfc-4231.kav).
