# std.crypto.p256_secret

`crypto.p256_secret() -> Bytes`: a new secret key for ECDSA on P-256 with SHA-256, as JWTs (`ES256`) and WebAuthn use. Spec [14.19](../../../../docs/spec/14-standard-library/19-crypto.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-new-key-each-time](basic-a-new-key-each-time.kav) | basic | positive | two keys differ |
| n/a | forms | | it takes no arguments: one way to call it |
| n/a | layout | | made by the tool from other cases |
| n/a | inputs | | it takes no arguments |
| n/a | types | | it takes nothing and gives `Bytes` |
| [nest-in-a-template.cases.toml](../nest-in-a-template.cases.toml) | nest | positive, 1 row | inside a template string: row `p256_secret` |
| [chain-to-list.cases.toml](../chain-to-list.cases.toml) | chain | positive, 1 row | `.to_list()` and on: row `p256_secret` |
| [places-in-a-spawned-task.cases.toml](../places-in-a-spawned-task.cases.toml) | places | positive, 1 row | the call a spawned task runs: row `p256_secret` |
| [mix-a-dict-of-keys.cases.toml](../mix-a-dict-of-keys.cases.toml) | mix | positive, 1 row | a key for each region in a dict, read in a `for` loop: row `p256_secret` |
| [edges-the-sizes-of-key-and-signature](edges-the-sizes-of-key-and-signature.kav) | edges | positive | a 138-byte key, a 65-byte public key, a 64-byte signature |
| [misuse-a-curve-name](misuse-a-curve-name.kav) | misuse | negative | a curve name given |
| n/a | fails | | the spec names no failure |
| [recipes-sign-a-token-with-es256](recipes-sign-a-token-with-es256.kav) | recipes | positive | an ES256 token signed and checked |
| [recipes-each-signature-differs](recipes-each-signature-differs.kav) | recipes | positive | two signatures of the same claims differ, both verify |
| [recipes-a-key-for-each-tenant](recipes-a-key-for-each-tenant.kav) | recipes | positive | a key for each tenant in a record |
| n/a | stages | | no `require` and no sized result: the result is the same whether its values are known while compiling or worked out while running |
