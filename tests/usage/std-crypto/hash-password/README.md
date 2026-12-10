# std.crypto.hash_password

`crypto.hash_password(password: String) -> String`: the password hashed with Argon2id, a new salt each time, as one text (`$argon2id$v=19$…`) to store. Spec [14.19](../../../../docs/spec/14-standard-library/19-crypto.md). A hash is never printed, as its salt is new each time.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-argon2id-text](basic-argon2id-text.kav) | basic | positive | the text's start |
| [forms-named-argument](forms-named-argument.kav) | forms | positive | `password:` by name |
| n/a | layout | | made by the tool from other cases |
| [inputs-a-password-from-a-call](inputs-a-password-from-a-call.kav) | inputs | positive | a variable, a call |
| n/a | types | | takes and gives a `String` |
| [nest-inside-check-password](nest-inside-check-password.kav) | nest | positive | made inside the check |
| [chain-split-into-fields](chain-split-into-fields.kav) | chain | positive | then `split` |
| [places-in-a-test-block](places-in-a-test-block.kav) | places | positive | in a `test` block |
| [mix-a-secret-field](mix-a-secret-field.kav) | mix | positive | kept in a `secret` field |
| [edges-empty-and-unicode-passwords](edges-empty-and-unicode-passwords.kav) | edges | positive | empty, Devanagari |
| [misuse-bytes-for-a-password](misuse-bytes-for-a-password.kav) | misuse | negative | `Bytes` refused |
| n/a | fails | | the spec names no failure |
| [recipes-sign-up-and-log-in](recipes-sign-up-and-log-in.kav) | recipes | positive | sign-up and log-in |
| [recipes-same-password-two-users](recipes-same-password-two-users.kav) | recipes | positive | the same password gives two different hashes, both check |
| [recipes-upgrade-an-old-hash](recipes-upgrade-an-old-hash.kav) | recipes | positive | an old SHA-256 hash upgraded at log-in |
| n/a | stages | | no `require` and no sized result: the result is the same whether its values are known while compiling or worked out while running |

A new salt each time: conformance [crypto-password-hashes-get-a-new-salt](../../../conformance/14-standard-library/crypto-password-hashes-get-a-new-salt.kav).
