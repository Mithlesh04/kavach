# std.crypto.rsa_verify

`crypto.rsa_verify(n: Bytes, e: Bytes, data: Bytes, signature: Bytes, pss: Bool = false) -> Bool`: whether `signature` is `data` signed with RSA and SHA-256 by the public key with modulus `n` and exponent `e`: PKCS #1 v1.5 (`RS256`), or PSS (`PS256`) with `pss: true`. Keys of 2048 to 8192 bits; only checking. Spec [14.19](../../../../docs/spec/14-standard-library/19-crypto.md). A positive case needs a real key and signature, so the cases use the ones of the conformance test.

| Case | Category | Check | About |
|---|---|---|---|
| [conformance: crypto-checks-rsa-signatures](../../../conformance/14-standard-library/crypto-checks-rsa-signatures.kav) | basic | conformance | RS256 and PS256 signatures checked, linked, not copied |
| [forms-named-arguments.cases.toml](../forms-named-arguments.cases.toml) | forms | positive, 1 row | every argument by name: row `rsa_verify` |
| n/a | layout | | made by the tool from other cases |
| [inputs-a-record-field.cases.toml](../inputs-a-record-field.cases.toml) | inputs | positive, 1 row | the key from a field of an anonymous record: row `rsa_verify` |
| n/a | types | | takes `Bytes` and a `Bool`, gives a `Bool` |
| [nest-in-a-template-keyed.cases.toml](../nest-in-a-template-keyed.cases.toml) | nest | positive, 1 row | inside a template string: row `rsa_verify` |
| n/a | chain | | it gives a `Bool`, which has no method to chain |
| [places-in-a-spawned-task-keyed.cases.toml](../places-in-a-spawned-task-keyed.cases.toml) | places | positive, 1 row | the call a spawned task runs: row `rsa_verify` |
| [mix-in-a-for-loop.cases.toml](../mix-in-a-for-loop.cases.toml) | mix | positive, 1 row | called for each note in a `for` loop: row `rsa_verify` |
| [edges-an-empty-signature](edges-an-empty-signature.kav) | edges | positive | an empty signature is `false` |
| [misuse-pss-as-text](misuse-pss-as-text.kav) | misuse | negative | the algorithm's name for `pss` |
| n/a | fails | | never fails: a bad signature gives `false` |
| [recipes-check-an-id-token-by-its-alg](recipes-check-an-id-token-by-its-alg.kav) | recipes | positive | `pss` chosen by a token's `alg` |
| [recipes-a-key-from-a-jwk](recipes-a-key-from-a-jwk.kav) | recipes | positive | n and e from a JWK in JSON |
| [recipes-pick-the-key-by-kid](recipes-pick-the-key-by-kid.kav) | recipes | positive | the key picked by kid; an unknown kid refused |
| n/a | stages | | no `require` and no sized result: the result is the same whether its values are known while compiling or worked out while running |
