# std.crypto.random_bytes

`crypto.random_bytes(n: Int) -> Bytes ! MemoryError`: `n` random bytes from the system's secure generator; a `MemoryError` when `n` is past 1 GB or the system won't give them, a panic when not handled (5.10). A negative `n` breaks `require n >= 0`. Spec [14.19](../../../../docs/spec/14-standard-library/19-crypto.md). The bytes themselves are never printed, only their length.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-key-sized-block](basic-a-key-sized-block.kav) | basic | positive | 32 bytes |
| [forms-named-argument](forms-named-argument.kav) | forms | positive | `n:` by name |
| n/a | layout | | made by the tool from other cases |
| [inputs-a-variable-and-an-expression](inputs-a-variable-and-an-expression.kav) | inputs | positive | a variable, an expression |
| n/a | types | | takes an `Int` and gives `Bytes` |
| [nest-in-arithmetic](nest-in-arithmetic.kav) | nest | positive | the length in arithmetic |
| [chain-a-salted-digest](chain-a-salted-digest.kav) | chain | positive | joined, then hashed |
| [places-inside-a-lambda](places-inside-a-lambda.kav) | places | positive | in a lambda given to `map` |
| [mix-pass-the-memory-error-on](mix-pass-the-memory-error-on.kav) | mix | positive | `try` in a function, `catch` in its caller |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 2 rows | one byte, a megabyte |
| [misuse-no-count](misuse-no-count.kav) | misuse | negative | no count |
| [fails-past-a-gigabyte-unhandled](fails-past-a-gigabyte-unhandled.kav) | fails | failure | past 1 GB, not handled: a panic |
| [fails-a-negative-count](fails-a-negative-count.kav) | fails | failure | a negative count worked out while running: a contract panic |
| [recipes-a-six-digit-code](recipes-a-six-digit-code.kav) | recipes | positive | a one-time code |
| [recipes-an-api-key-kept-as-a-digest](recipes-an-api-key-kept-as-a-digest.kav) | recipes | positive | an API key shown once, kept as its digest |
| [recipes-a-nonce-in-front-of-each-message](recipes-a-nonce-in-front-of-each-message.kav) | recipes | positive | a 12-byte nonce in front of each message |
| [stages-a-known-negative-count](stages-a-known-negative-count.kav) | stages | negative | `-1` written in the code is a compile error; a count past 1 GB is a `MemoryError` while running either way (5.10) |

0 bytes, new bytes each time, and the error handled: conformance [crypto-random-bytes-and-tokens-are-new-each-time](../../../conformance/14-standard-library/crypto-random-bytes-and-tokens-are-new-each-time.kav), [crypto-random-bytes-too-many-fails-with-a-memory-error](../../../conformance/14-standard-library/crypto-random-bytes-too-many-fails-with-a-memory-error.kav).
