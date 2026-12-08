# std.crypto.p256_secret

`crypto.p256_secret() -> Bytes`: a new secret key for ECDSA on P-256 with SHA-256, as JWTs (`ES256`) and WebAuthn use. Spec [14.19](../../../../docs/spec/14-standard-library/19-crypto.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-new-key-each-time](basic-a-new-key-each-time.kav) | basic | positive | two keys differ |
| n/a | forms | | it takes no arguments: one way to call it |
| n/a | layout | | made by the tool from other cases |
| n/a | inputs | | it takes no arguments |
| n/a | types | | it takes nothing and gives `Bytes` |
| [edges-the-sizes-of-key-and-signature](edges-the-sizes-of-key-and-signature.kav) | edges | positive | a 138-byte key, a 65-byte public key, a 64-byte signature |
| [misuse-a-curve-name](misuse-a-curve-name.kav) | misuse | negative | a curve name given |
| n/a | fails | | the spec names no failure |
| [recipes-sign-a-token-with-es256](recipes-sign-a-token-with-es256.kav) | recipes | positive | an ES256 token signed and checked |
| n/a | stages | | no `require` and no sized result: the result is the same whether its values are known while compiling or worked out while running |

Not covered yet: nest, chain, places, mix.
