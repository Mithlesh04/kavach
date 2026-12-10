# std.crypto.p256_public

`crypto.p256_public(key: Bytes) -> Bytes ! CryptoError`: the public key that goes with the P-256 secret key `key`; `BadKey` for a key of another kind. Spec [14.19](../../../../docs/spec/14-standard-library/19-crypto.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-the-same-key-each-time](basic-the-same-key-each-time.kav) | basic | positive | the same public key twice |
| [forms-named-arguments.cases.toml](../forms-named-arguments.cases.toml) | forms | positive, 1 row | every argument by name: row `p256_public` |
| n/a | layout | | made by the tool from other cases |
| [inputs-a-record-field.cases.toml](../inputs-a-record-field.cases.toml) | inputs | positive, 1 row | the key from a field of an anonymous record: row `p256_public` |
| n/a | types | | takes and gives `Bytes` |
| [nest-in-a-template-keyed.cases.toml](../nest-in-a-template-keyed.cases.toml) | nest | positive, 1 row | inside a template string: row `p256_public` |
| [chain-to-list-keyed.cases.toml](../chain-to-list-keyed.cases.toml) | chain | positive, 1 row | `.to_list()` and on: row `p256_public` |
| [places-in-a-spawned-task-keyed.cases.toml](../places-in-a-spawned-task-keyed.cases.toml) | places | positive, 1 row | the call a spawned task runs: row `p256_public` |
| [mix-in-a-for-loop.cases.toml](../mix-in-a-for-loop.cases.toml) | mix | positive, 1 row | called for each note in a `for` loop: row `p256_public` |
| [edges-keys-of-another-kind.cases.toml](../edges-keys-of-another-kind.cases.toml) | edges | positive, 2 rows | keys of another kind, one byte, cut short: `BadKey`, caught: rows for `p256_public` |
| [misuse-without-try](misuse-without-try.kav) | misuse | negative | the error left unhandled |
| [conformance: crypto-keys-of-another-kind-are-bad-key](../../../conformance/14-standard-library/crypto-keys-of-another-kind-are-bad-key.kav) | fails | conformance | `BadKey` for an Ed25519 key and for no bytes, linked, not copied |
| [recipes-share-the-key-as-text](recipes-share-the-key-as-text.kav) | recipes | positive | shared as URL-safe base64 text |
| [recipes-publish-as-a-jwk](recipes-publish-as-a-jwk.kav) | recipes | positive | the key as a JWK: x and y from its halves |
| [recipes-only-p256-keys-give-one](recipes-only-p256-keys-give-one.kav) | recipes | positive | an Ed25519 key gives BadKey |
| n/a | stages | | no `require` and no sized result: the result is the same whether its values are known while compiling or worked out while running |
