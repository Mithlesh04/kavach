# std.crypto.ed25519_sign

`crypto.ed25519_sign(key: Bytes, data: Bytes) -> Bytes ! CryptoError`: the Ed25519 signature of `data` with the secret key `key` (from `crypto.ed25519_secret()`); `BadKey` for a key of another kind. Spec [14.19](../../../../docs/spec/14-standard-library/19-crypto.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-sign-and-verify](basic-sign-and-verify.kav) | basic | positive | signed, then verified |
| [forms-named-arguments](forms-named-arguments.kav) | forms | positive | `key:` and `data:` by name |
| n/a | layout | | made by the tool from other cases |
| [inputs-data-from-a-call](inputs-data-from-a-call.kav) | inputs | positive | data from a call, key passed in |
| n/a | types | | takes two `Bytes` and gives `Bytes` |
| [nest-inside-verify](nest-inside-verify.kav) | nest | positive | inside `ed25519_verify` |
| [chain-the-signature-checks-only-its-data](chain-the-signature-checks-only-its-data.kav) | chain | positive | other data, another key |
| [places-in-a-test-block](places-in-a-test-block.kav) | places | positive | with `try` in a `test` block |
| [mix-catch-with-a-default](mix-catch-with-a-default.kav) | mix | positive | `catch` with a default |
| [mix-a-signer-with-a-secret-field](mix-a-signer-with-a-secret-field.kav) | mix | positive | a record with its key in a `secret` field gives out signatures and its public key |
| [edges-empty-and-large-data](edges-empty-and-large-data.kav) | edges | positive | empty, a megabyte |
| [misuse-without-try](misuse-without-try.kav) | misuse | negative | the error left unhandled |
| [fails-an-empty-key](fails-an-empty-key.kav) | fails | failure | `BadKey` |
| [recipes-sign-a-release](recipes-sign-a-release.kav) | recipes | positive | a signed release manifest |
| [recipes-a-signed-json-manifest](recipes-a-signed-json-manifest.kav) | recipes | positive | a JSON manifest signed in a JSON envelope |
| [recipes-a-chained-audit-log](recipes-a-chained-audit-log.kav) | recipes | positive | each log line signed with the previous signature |
| n/a | stages | | no `require` and no sized result: the result is the same whether its values are known while compiling or worked out while running |

RFC 8032's vectors, the same signature each time, and keys of other kinds: conformance [crypto-ed25519-verifies-rfc-8032-vectors](../../../conformance/14-standard-library/crypto-ed25519-verifies-rfc-8032-vectors.kav), [crypto-ed25519-signs-the-same-way-each-time](../../../conformance/14-standard-library/crypto-ed25519-signs-the-same-way-each-time.kav), [crypto-keys-of-another-kind-are-bad-key](../../../conformance/14-standard-library/crypto-keys-of-another-kind-are-bad-key.kav).
