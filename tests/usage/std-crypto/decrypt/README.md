# std.crypto.decrypt

`crypto.decrypt(key: Bytes, sealed: Bytes) -> Bytes ! CryptoError`: the data `encrypt` sealed; fails with `Tampered` when `sealed` was changed or the key is another, and `BadKey` for a key of the wrong size. Spec [14.19](../../../../docs/spec/14-standard-library/19-crypto.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-open-sealed-data](basic-open-sealed-data.kav) | basic | positive | opened as text |
| [forms-named-arguments](forms-named-arguments.kav) | forms | positive | `key:` and `sealed:` by name |
| n/a | layout | | made by the tool from other cases |
| [inputs-sealed-records-in-a-list](inputs-sealed-records-in-a-list.kav) | inputs | positive | a loop variable |
| n/a | types | | takes two `Bytes` and gives `Bytes` |
| [nest-in-a-comparison](nest-in-a-comparison.kav) | nest | positive | inside `==` |
| [chain-open-then-read-text](chain-open-then-read-text.kav) | chain | positive | `text`, then `split` |
| [places-a-match-arm](places-a-match-arm.kav) | places | positive | in a `match` arm |
| [mix-a-base64-cookie](mix-a-base64-cookie.kav) | mix | positive | with `std.base64` |
| [edges-empty-data](edges-empty-data.kav) | edges | positive | empty data |
| [misuse-the-arguments-swapped](misuse-the-arguments-swapped.kav) | misuse | failure | `BadKey` when swapped |
| [fails-a-byte-added](fails-a-byte-added.kav) | fails | failure | `Tampered` |
| [recipes-open-with-the-old-key](recipes-open-with-the-old-key.kav) | recipes | positive | the new key first, then the old one |
| [recipes-a-sealed-session-cookie](recipes-a-sealed-session-cookie.kav) | recipes | positive | a good cookie, one cut short (Tampered), one not base64 |
| [recipes-open-sealed-settings](recipes-open-sealed-settings.kav) | recipes | positive | sealed settings opened into a dict; another key's line reported |
| n/a | stages | | no `require` and no sized result: the result is the same whether its values are known while compiling or worked out while running |

Another key, and each part changed or cut short: conformance [crypto-decrypt-refuses-changed-or-foreign-data](../../../conformance/14-standard-library/crypto-decrypt-refuses-changed-or-foreign-data.kav). Known sealed values: [crypto-aes-gcm-opens-known-sealed-values](../../../conformance/14-standard-library/crypto-aes-gcm-opens-known-sealed-values.kav).
