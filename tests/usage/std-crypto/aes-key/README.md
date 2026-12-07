# std.crypto.aes_key

`crypto.aes_key() -> Bytes`: a new 256-bit AES key, for `encrypt` and `decrypt`. Spec [14.19](../../../../docs/spec/14-standard-library/19-crypto.md). A key is never printed, only its size.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-256-bit-key](basic-a-256-bit-key.kav) | basic | positive | 256 bits |
| n/a | forms | | it takes no arguments: one way to call it |
| n/a | layout | | made by the tool from other cases |
| n/a | inputs | | it takes no arguments |
| n/a | types | | it takes nothing and gives `Bytes` |
| [misuse-a-size-for-the-key](misuse-a-size-for-the-key.kav) | misuse | negative | a size given |
| n/a | fails | | the spec names no failure |
| [recipes-a-key-for-each-customer](recipes-a-key-for-each-customer.kav) | recipes | positive | one key for each customer |
| n/a | stages | | no `require` and no sized result: the result is the same whether its values are known while compiling or worked out while running |

Not covered yet: nest, chain, places, mix, edges. A new key each time and its size: conformance [crypto-sealing-uses-a-new-nonce-each-time](../../../conformance/14-standard-library/crypto-sealing-uses-a-new-nonce-each-time.kav).
