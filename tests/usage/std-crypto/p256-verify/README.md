# std.crypto.p256_verify

`crypto.p256_verify(public: Bytes, data: Bytes, signature: Bytes) -> Bool`: whether `signature` is `data` signed by the P-256 key `public` goes with. It never fails: anything else is `false`. Spec [14.19](../../../../docs/spec/14-standard-library/19-crypto.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-good-signature](basic-a-good-signature.kav) | basic | positive | true for its data |
| [forms-named-arguments.cases.toml](../forms-named-arguments.cases.toml) | forms | positive, 1 row | every argument by name: row `p256_verify` |
| n/a | layout | | made by the tool from other cases |
| [inputs-a-record-field.cases.toml](../inputs-a-record-field.cases.toml) | inputs | positive, 1 row | the key from a field of an anonymous record: row `p256_verify` |
| n/a | types | | takes three `Bytes` and gives a `Bool` |
| [nest-in-a-template-keyed.cases.toml](../nest-in-a-template-keyed.cases.toml) | nest | positive, 1 row | inside a template string: row `p256_verify` |
| n/a | chain | | it gives a `Bool`, which has no method to chain |
| [places-in-a-spawned-task-keyed.cases.toml](../places-in-a-spawned-task-keyed.cases.toml) | places | positive, 1 row | the call a spawned task runs: row `p256_verify` |
| [mix-in-a-for-loop.cases.toml](../mix-in-a-for-loop.cases.toml) | mix | positive, 1 row | called for each note in a `for` loop: row `p256_verify` |
| [edges-empty-and-cut-signatures](edges-empty-and-cut-signatures.kav) | edges | positive | empty, cut short |
| [misuse-try-where-nothing-fails](misuse-try-where-nothing-fails.kav) | misuse | warning | `try` on a `Bool`: a warning |
| [misuse-text-for-the-data](misuse-text-for-the-data.kav) | misuse | negative | text where `Bytes` are asked for |
| n/a | fails | | never fails: a bad signature or key gives `false` |
| [recipes-count-trusted-readings](recipes-count-trusted-readings.kav) | recipes | positive | meter readings kept by their signature |
| [recipes-accept-any-current-key](recipes-accept-any-current-key.kav) | recipes | positive | a token accepted under any current key during a key change |
| [recipes-check-the-length-first](recipes-check-the-length-first.kav) | recipes | positive | the signature's length checked in a match with a guard |
| n/a | stages | | no `require` and no sized result: the result is the same whether its values are known while compiling or worked out while running |

Changed data and signatures, another key, an Ed25519 signature: conformance [crypto-p256-refuses-changed-signatures](../../../conformance/14-standard-library/crypto-p256-refuses-changed-signatures.kav).
