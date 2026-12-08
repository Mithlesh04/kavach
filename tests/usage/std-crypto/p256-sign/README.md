# std.crypto.p256_sign

`crypto.p256_sign(key: Bytes, data: Bytes) -> Bytes ! CryptoError`: the ECDSA P-256 signature of `data` with the secret key `key`; `BadKey` for a key of another kind. Spec [14.19](../../../../docs/spec/14-standard-library/19-crypto.md). Signing mixes in a fresh random value, so the same key and data give a different signature each time; check one with `p256_verify`.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-sign-and-verify](basic-sign-and-verify.kav) | basic | positive | signed, then verified |
| n/a | layout | | made by the tool from other cases |
| n/a | types | | takes two `Bytes` and gives `Bytes` |
| [misuse-without-try](misuse-without-try.kav) | misuse | negative | the error left unhandled |
| [conformance: crypto-keys-of-another-kind-are-bad-key](../../../conformance/14-standard-library/crypto-keys-of-another-kind-are-bad-key.kav) | fails | conformance | `BadKey` for an Ed25519 key, linked, not copied |
| [edges-the-same-data-signed-twice](edges-the-same-data-signed-twice.kav) | edges | positive | two different signatures, both valid |
| [recipes-answer-a-login-challenge](recipes-answer-a-login-challenge.kav) | recipes | positive | a signed login challenge |
| n/a | stages | | no `require` and no sized result: the result is the same whether its values are known while compiling or worked out while running |

Not covered yet: forms, inputs, nest, chain, places, mix.
