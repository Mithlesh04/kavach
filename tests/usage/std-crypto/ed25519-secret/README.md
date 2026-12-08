# std.crypto.ed25519_secret

`crypto.ed25519_secret() -> Bytes`: a new Ed25519 secret key, for `ed25519_public` and `ed25519_sign`. Spec [14.19](../../../../docs/spec/14-standard-library/19-crypto.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-new-key-each-time](basic-a-new-key-each-time.kav) | basic | positive | two keys differ |
| n/a | forms | | it takes no arguments: one way to call it |
| n/a | layout | | made by the tool from other cases |
| n/a | inputs | | it takes no arguments |
| n/a | types | | it takes nothing and gives `Bytes` |
| [edges-the-sizes-of-key-and-signature](edges-the-sizes-of-key-and-signature.kav) | edges | positive | an 83-byte key, a 32-byte public key, a 64-byte signature |
| [misuse-a-seed-for-the-key](misuse-a-seed-for-the-key.kav) | misuse | negative | a seed given |
| n/a | fails | | the spec names no failure |
| [recipes-a-key-for-each-device](recipes-a-key-for-each-device.kav) | recipes | positive | one key for each device |
| n/a | stages | | no `require` and no sized result: the result is the same whether its values are known while compiling or worked out while running |

Not covered yet: nest, chain, places, mix. Kept in a `secret` field: conformance [crypto-secret-keys-pass-to-crypto](../../../conformance/14-standard-library/crypto-secret-keys-pass-to-crypto.kav), [crypto-secret-keys-dont-print](../../../conformance/14-standard-library/crypto-secret-keys-dont-print.kav).
