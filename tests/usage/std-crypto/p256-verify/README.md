# std.crypto.p256_verify

`crypto.p256_verify(public: Bytes, data: Bytes, signature: Bytes) -> Bool`: whether `signature` is `data` signed by the P-256 key `public` goes with. It never fails: anything else is `false`. Spec [14.19](../../../../docs/spec/14-standard-library/19-crypto.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-good-signature](basic-a-good-signature.kav) | basic | positive | true for its data |
| n/a | layout | | made by the tool from other cases |
| n/a | types | | takes three `Bytes` and gives a `Bool` |
| [edges-empty-and-cut-signatures](edges-empty-and-cut-signatures.kav) | edges | positive | empty, cut short |
| [misuse-try-where-nothing-fails](misuse-try-where-nothing-fails.kav) | misuse | negative | `try` on a `Bool` |
| n/a | fails | | never fails: a bad signature or key gives `false` |
| [recipes-count-trusted-readings](recipes-count-trusted-readings.kav) | recipes | positive | meter readings kept by their signature |
| n/a | stages | | no `require` and no sized result: the result is the same whether its values are known while compiling or worked out while running |

Not covered yet: forms, inputs, nest, chain, places, mix. Changed data and signatures, another key, an Ed25519 signature: conformance [crypto-p256-refuses-changed-signatures](../../../conformance/14-standard-library/crypto-p256-refuses-changed-signatures.kav).
