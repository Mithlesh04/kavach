# std.crypto.ed25519_verify

`crypto.ed25519_verify(public: Bytes, data: Bytes, signature: Bytes) -> Bool`: whether `signature` is `data` signed by the key `public` goes with. It never fails: anything else is `false`. Spec [14.19](../../../../docs/spec/14-standard-library/19-crypto.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-good-signature](basic-a-good-signature.kav) | basic | positive | true for its data |
| [forms-named-arguments](forms-named-arguments.kav) | forms | positive | every argument by name |
| n/a | layout | | made by the tool from other cases |
| [inputs-messages-in-a-loop](inputs-messages-in-a-loop.kav) | inputs | positive | a loop variable |
| n/a | types | | takes three `Bytes` and gives a `Bool` |
| [nest-in-a-condition](nest-in-a-condition.kav) | nest | positive | in an `if` |
| [chain-count-the-good-signatures](chain-count-the-good-signatures.kav) | chain | positive | inside `count` |
| [places-in-a-test-block](places-in-a-test-block.kav) | places | positive | in a `test` block |
| [mix-filter-signed-records](mix-filter-signed-records.kav) | mix | positive | records filtered by it |
| [edges-bad-signatures-are-false](edges-bad-signatures-are-false.kav) | edges | positive | empty, short, long |
| [misuse-try-where-nothing-fails](misuse-try-where-nothing-fails.kav) | misuse | warning | `try` on a `Bool`: a warning |
| [misuse-text-for-the-data](misuse-text-for-the-data.kav) | misuse | negative | text where `Bytes` are asked for |
| n/a | fails | | never fails: a bad signature or key gives `false` |
| [recipes-check-a-signed-update](recipes-check-a-signed-update.kav) | recipes | positive | an updater checks its patches |
| [recipes-a-signed-request-header](recipes-a-signed-request-header.kav) | recipes | positive | an X-Signature header answered 200, 403, 400 or 401 |
| [recipes-two-of-three-approvers](recipes-two-of-three-approvers.kav) | recipes | positive | two of three approvals needed |
| n/a | stages | | no `require` and no sized result: the result is the same whether its values are known while compiling or worked out while running |

RFC 8032's vectors and changed bytes: conformance [crypto-ed25519-verifies-rfc-8032-vectors](../../../conformance/14-standard-library/crypto-ed25519-verifies-rfc-8032-vectors.kav).
