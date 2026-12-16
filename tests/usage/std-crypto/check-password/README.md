# std.crypto.check_password

`crypto.check_password(password: String, hash: String) -> Bool`: whether `password` is the one `hash` was made from; `false` for a `hash` that isn't one. Spec [14.19](../../../../docs/spec/14-standard-library/19-crypto.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-right-and-wrong](basic-right-and-wrong.kav) | basic | positive | the right password and a wrong one |
| [forms-named-arguments](forms-named-arguments.kav) | forms | positive | `password:` and `hash:` by name |
| n/a | layout | | made by the tool from other cases |
| [inputs-attempts-from-a-list](inputs-attempts-from-a-list.kav) | inputs | positive | a loop variable |
| [inputs-a-secret-hash](inputs-a-secret-hash.kav) | inputs | positive | the hash from a secret field, with no reveal |
| n/a | types | | takes two `String`s and gives a `Bool` |
| [nest-in-a-condition](nest-in-a-condition.kav) | nest | positive | in an `if` |
| [chain-map-and-count](chain-map-and-count.kav) | chain | positive | `map`, then `count` |
| [places-a-match-arm](places-a-match-arm.kav) | places | positive | in a `match` arm |
| [mix-lock-after-three-tries](mix-lock-after-three-tries.kav) | mix | positive | a `for` loop with `break` |
| [edges-near-misses](edges-near-misses.kav) | edges | positive | a space, case, empty |
| [edges-the-arguments-swapped](edges-the-arguments-swapped.kav) | edges | positive | swapped: the "hash" isn't one, so `false` |
| [misuse-the-hash-left-out](misuse-the-hash-left-out.kav) | misuse | negative | no hash |
| n/a | fails | | never fails: text that isn't a hash gives `false` |
| [recipes-change-a-password](recipes-change-a-password.kav) | recipes | positive | change a password |
| [recipes-a-json-log-in](recipes-a-json-log-in.kav) | recipes | positive | a JSON log-in answered 200, 401 or 400 |
| [recipes-refuse-a-recent-password](recipes-refuse-a-recent-password.kav) | recipes | positive | a new password refused when it is one of the last three |
| n/a | stages | | no `require` and no sized result: the result is the same whether its values are known while compiling or worked out while running |

Text that isn't a hash, and a changed hash: conformance [crypto-check-password-is-false-for-text-that-isnt-a-hash](../../../conformance/14-standard-library/crypto-check-password-is-false-for-text-that-isnt-a-hash.kav).
