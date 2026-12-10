# std.crypto.ed25519_public

`crypto.ed25519_public(key: Bytes) -> Bytes ! CryptoError`: the public key that goes with the Ed25519 secret key `key`; `BadKey` for a key of another kind. Spec [14.19](../../../../docs/spec/14-standard-library/19-crypto.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-the-same-key-each-time](basic-the-same-key-each-time.kav) | basic | positive | the same public key twice |
| [forms-named-arguments.cases.toml](../forms-named-arguments.cases.toml) | forms | positive, 1 row | every argument by name: row `ed25519_public` |
| n/a | layout | | made by the tool from other cases |
| [inputs-a-record-field.cases.toml](../inputs-a-record-field.cases.toml) | inputs | positive, 1 row | the key from a field of an anonymous record: row `ed25519_public` |
| n/a | types | | takes and gives `Bytes` |
| [nest-in-a-template-keyed.cases.toml](../nest-in-a-template-keyed.cases.toml) | nest | positive, 1 row | inside a template string: row `ed25519_public` |
| [chain-to-list-keyed.cases.toml](../chain-to-list-keyed.cases.toml) | chain | positive, 1 row | `.to_list()` and on: row `ed25519_public` |
| [places-in-a-spawned-task-keyed.cases.toml](../places-in-a-spawned-task-keyed.cases.toml) | places | positive, 1 row | the call a spawned task runs: row `ed25519_public` |
| [mix-in-a-for-loop.cases.toml](../mix-in-a-for-loop.cases.toml) | mix | positive, 1 row | called for each note in a `for` loop: row `ed25519_public` |
| [edges-keys-of-another-kind.cases.toml](../edges-keys-of-another-kind.cases.toml) | edges | positive, 3 rows | keys of another kind, one byte, cut short: `BadKey`, caught: rows for `ed25519_public` |
| [misuse-without-try](misuse-without-try.kav) | misuse | negative | the error left unhandled |
| [fails-an-empty-key](fails-an-empty-key.kav) | fails | failure | `BadKey` for no bytes |
| [recipes-share-the-key-as-text](recipes-share-the-key-as-text.kav) | recipes | positive | shared as base64 text |
| [recipes-look-up-keys-by-id](recipes-look-up-keys-by-id.kav) | recipes | positive | trusted keys looked up by a key id from their digest |
| [recipes-check-keys-in-a-key-store](recipes-check-keys-in-a-key-store.kav) | recipes | positive | bytes that aren't an Ed25519 key give BadKey |
| n/a | stages | | no `require` and no sized result: the result is the same whether its values are known while compiling or worked out while running |

Keys of other kinds: conformance [crypto-keys-of-another-kind-are-bad-key](../../../conformance/14-standard-library/crypto-keys-of-another-kind-are-bad-key.kav).
