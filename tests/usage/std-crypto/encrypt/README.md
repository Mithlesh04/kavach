# std.crypto.encrypt

`crypto.encrypt(key: Bytes, data: Bytes) -> Bytes ! CryptoError`: `data` sealed with AES-256-GCM: a new random nonce, then the ciphertext and its tag. The key comes from `crypto.aes_key()`; another size fails with `BadKey`. Spec [14.19](../../../../docs/spec/14-standard-library/19-crypto.md). Sealed bytes are never printed, as the nonce is new each time.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-seal-and-open](basic-seal-and-open.kav) | basic | positive | sealed and opened |
| [forms-named-arguments](forms-named-arguments.kav) | forms | positive | `key:` and `data:` by name |
| n/a | layout | | made by the tool from other cases |
| [inputs-a-key-from-a-call](inputs-a-key-from-a-call.kav) | inputs | positive | a key from a call, data from a variable |
| n/a | types | | takes two `Bytes` and gives `Bytes` |
| [nest-the-sealed-length](nest-the-sealed-length.kav) | nest | positive | longer than the data |
| [chain-seal-open-read](chain-seal-open-read.kav) | chain | positive | `encrypt`, `decrypt`, `text`, `upper` |
| [places-inside-a-lambda](places-inside-a-lambda.kav) | places | positive | in a lambda, with `catch` |
| [mix-a-secret-key-field](mix-a-secret-key-field.kav) | mix | positive | a key in a `secret` field, used by methods |
| [edges-empty-and-large-data](edges-empty-and-large-data.kav) | edges | positive | empty, a megabyte |
| [misuse-without-try](misuse-without-try.kav) | misuse | negative | the error left unhandled |
| [conformance: crypto-aes-keys-are-32-bytes](../../../conformance/14-standard-library/crypto-aes-keys-are-32-bytes.kav) | fails | conformance | `BadKey` for keys of other sizes, linked, not copied |
| [recipes-store-a-card-number](recipes-store-a-card-number.kav) | recipes | positive | a card number stored sealed |
| [recipes-a-sealed-json-record](recipes-a-sealed-json-record.kav) | recipes | positive | a record as JSON, sealed and stored as base64 |
| [recipes-compress-then-seal](recipes-compress-then-seal.kav) | recipes | positive | compressed before sealing, opened in reverse |
| n/a | stages | | no `require` and no sized result: the result is the same whether its values are known while compiling or worked out while running |

A new nonce each time: conformance [crypto-sealing-uses-a-new-nonce-each-time](../../../conformance/14-standard-library/crypto-sealing-uses-a-new-nonce-each-time.kav).
