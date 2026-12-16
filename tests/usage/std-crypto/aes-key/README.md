# std.crypto.aes_key

`crypto.aes_key() -> Bytes`: a new 256-bit AES key, for `encrypt` and `decrypt`. Spec [14.19](../../../../docs/spec/14-standard-library/19-crypto.md). A key is never printed, only its size.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-256-bit-key](basic-a-256-bit-key.kav) | basic | positive | 256 bits |
| n/a | forms | | it takes no arguments: one way to call it |
| n/a | layout | | made by the tool from other cases |
| n/a | inputs | | it takes no arguments |
| n/a | types | | it takes nothing and gives `Bytes` |
| [nest-in-a-template.cases.toml](../nest-in-a-template.cases.toml) | nest | positive, 1 row | inside a template string: row `aes_key` |
| [chain-to-list.cases.toml](../chain-to-list.cases.toml) | chain | positive, 1 row | `.to_list()` and on: row `aes_key` |
| [places-in-a-spawned-task.cases.toml](../places-in-a-spawned-task.cases.toml) | places | positive, 1 row | the call a spawned task runs: row `aes_key` |
| [mix-a-dict-of-keys.cases.toml](../mix-a-dict-of-keys.cases.toml) | mix | positive, 1 row | a key for each region in a dict, read in a `for` loop: row `aes_key` |
| n/a | edges | | it takes no arguments, so it has no edge values; a new key each time, and its size, are in conformance (below) |
| [misuse-a-size-for-the-key](misuse-a-size-for-the-key.kav) | misuse | negative | a size given |
| n/a | fails | | the spec names no failure |
| [recipes-a-key-for-each-customer](recipes-a-key-for-each-customer.kav) | recipes | positive | one key for each customer |
| [recipes-envelope-encryption](recipes-envelope-encryption.kav) | recipes | positive | a data key for each file, sealed with the master key |
| [recipes-rotate-to-a-new-key](recipes-rotate-to-a-new-key.kav) | recipes | positive | notes sealed again with a new key; the old one opens none |
| [recipes-keep-a-key-as-text](recipes-keep-a-key-as-text.kav) | recipes | positive | a key kept as base64 text, revealed on purpose and read back |
| n/a | stages | | no `require` and no sized result: the result is the same whether its values are known while compiling or worked out while running |

A new key each time and its size: conformance [crypto-sealing-uses-a-new-nonce-each-time](../../../conformance/14-standard-library/crypto-sealing-uses-a-new-nonce-each-time.kav).
