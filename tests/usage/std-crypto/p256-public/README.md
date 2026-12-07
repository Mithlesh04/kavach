# std.crypto.p256_public

`crypto.p256_public(key: Bytes) -> Bytes ! CryptoError`: the public key that goes with the P-256 secret key `key`; `BadKey` for a key of another kind. Spec [14.19](../../../../docs/spec/14-standard-library/19-crypto.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-the-same-key-each-time](basic-the-same-key-each-time.kav) | basic | positive | the same public key twice |
| n/a | layout | | made by the tool from other cases |
| n/a | types | | takes and gives `Bytes` |
| [misuse-without-try](misuse-without-try.kav) | misuse | negative | the error left unhandled |
| [conformance: crypto-keys-of-another-kind-are-bad-key](../../../conformance/14-standard-library/crypto-keys-of-another-kind-are-bad-key.kav) | fails | conformance | `BadKey` for an Ed25519 key and for no bytes, linked, not copied |
| [recipes-share-the-key-as-text](recipes-share-the-key-as-text.kav) | recipes | positive | shared as URL-safe base64 text |
| n/a | stages | | no `require` and no sized result: the result is the same whether its values are known while compiling or worked out while running |

Not covered yet: forms, inputs, nest, chain, places, mix, edges.
