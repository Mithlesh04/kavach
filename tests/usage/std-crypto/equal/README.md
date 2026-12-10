# std.crypto.equal

`crypto.equal(a: Bytes, b: Bytes) -> Bool`: whether two `Bytes` are the same, taking the same time wherever they differ, so a secret can't be guessed byte by byte from timing. Spec [14.19](../../../../docs/spec/14-standard-library/19-crypto.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-same-bytes](basic-same-bytes.kav) | basic | positive | equal and not |
| [forms-named-arguments](forms-named-arguments.kav) | forms | positive | `a:` and `b:` by name |
| n/a | layout | | made by the tool from other cases |
| [inputs-a-digest-and-written-bytes](inputs-a-digest-and-written-bytes.kav) | inputs | positive | a slice of a digest and written bytes |
| n/a | types | | takes two `Bytes` and gives a `Bool`; a fixed length is a `Bytes` (2.13), as in inputs |
| [nest-in-a-condition](nest-in-a-condition.kav) | nest | positive | `not` in an `if` |
| [chain-compare-slices](chain-compare-slices.kav) | chain | positive | slices fed to it |
| [places-inside-an-any-lambda](places-inside-an-any-lambda.kav) | places | positive | in the lambda of `any` |
| [mix-if-let-on-a-stored-token](mix-if-let-on-a-stored-token.kav) | mix | positive | with `if let` on a dict lookup |
| [edges-empty-one-and-large](edges-empty-one-and-large.kav) | edges | positive | empty, one byte, a megabyte |
| [misuse-text-for-bytes](misuse-text-for-bytes.kav) | misuse | negative | text is refused |
| n/a | fails | | never fails: any two `Bytes` compare |
| [recipes-check-an-api-key](recipes-check-an-api-key.kav) | recipes | positive | an API key checked by its digest |
| [recipes-check-a-csrf-token](recipes-check-a-csrf-token.kav) | recipes | positive | a CSRF token from a form against the session's |
| [recipes-use-a-recovery-code-once](recipes-use-a-recovery-code-once.kav) | recipes | positive | recovery codes kept as digests, each used once |
| n/a | stages | | no `require` and no sized result: the result is the same whether its values are known while compiling or worked out while running |

A byte changed at either end, a prefix, one byte more: conformance [crypto-equal-compares-every-byte](../../../conformance/14-standard-library/crypto-equal-compares-every-byte.kav).
