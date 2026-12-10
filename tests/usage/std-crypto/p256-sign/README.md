# std.crypto.p256_sign

`crypto.p256_sign(key: Bytes, data: Bytes) -> Bytes ! CryptoError`: the ECDSA P-256 signature of `data` with the secret key `key`; `BadKey` for a key of another kind. Spec [14.19](../../../../docs/spec/14-standard-library/19-crypto.md). Signing mixes in a fresh random value, so the same key and data give a different signature each time; check one with `p256_verify`.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-sign-and-verify](basic-sign-and-verify.kav) | basic | positive | signed, then verified |
| [forms-named-arguments.cases.toml](../forms-named-arguments.cases.toml) | forms | positive, 1 row | every argument by name: row `p256_sign` |
| n/a | layout | | made by the tool from other cases |
| [inputs-a-record-field.cases.toml](../inputs-a-record-field.cases.toml) | inputs | positive, 1 row | the key from a field of an anonymous record: row `p256_sign` |
| n/a | types | | takes two `Bytes` and gives `Bytes` |
| [nest-in-a-template-keyed.cases.toml](../nest-in-a-template-keyed.cases.toml) | nest | positive, 1 row | inside a template string: row `p256_sign` |
| [chain-to-list-keyed.cases.toml](../chain-to-list-keyed.cases.toml) | chain | positive, 1 row | `.to_list()` and on: row `p256_sign` |
| [places-in-a-spawned-task-keyed.cases.toml](../places-in-a-spawned-task-keyed.cases.toml) | places | positive, 1 row | the call a spawned task runs: row `p256_sign` |
| [mix-in-a-for-loop.cases.toml](../mix-in-a-for-loop.cases.toml) | mix | positive, 1 row | called for each note in a `for` loop: row `p256_sign` |
| [edges-the-same-data-signed-twice](edges-the-same-data-signed-twice.kav) | edges | positive | two different signatures, both valid |
| [misuse-without-try](misuse-without-try.kav) | misuse | negative | the error left unhandled |
| [conformance: crypto-keys-of-another-kind-are-bad-key](../../../conformance/14-standard-library/crypto-keys-of-another-kind-are-bad-key.kav) | fails | conformance | `BadKey` for an Ed25519 key, linked, not copied |
| [recipes-answer-a-login-challenge](recipes-answer-a-login-challenge.kav) | recipes | positive | a signed login challenge |
| [recipes-an-es256-jwt](recipes-an-es256-jwt.kav) | recipes | positive | an ES256 JWT built, split and checked |
| [recipes-sign-the-day-s-orders](recipes-sign-the-day-s-orders.kav) | recipes | positive | the day's orders signed; the changed one found |
| n/a | stages | | no `require` and no sized result: the result is the same whether its values are known while compiling or worked out while running |
