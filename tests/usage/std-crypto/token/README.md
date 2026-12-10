# std.crypto.token

`crypto.token() -> String`: 32 random bytes as URL-safe base64 text: a session id, a reset link, an API key. Spec [14.19](../../../../docs/spec/14-standard-library/19-crypto.md). A token is never printed, only its length and its characters' kind.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-43-characters](basic-43-characters.kav) | basic | positive | 43 characters |
| n/a | forms | | it takes no arguments: one way to call it |
| n/a | layout | | made by the tool from other cases |
| n/a | inputs | | it takes no arguments |
| n/a | types | | it takes nothing and gives a `String` |
| [nest-in-a-reset-link](nest-in-a-reset-link.kav) | nest | positive | inside interpolation |
| [chain-only-url-safe-characters](chain-only-url-safe-characters.kav) | chain | positive | `chars`, then `all` |
| [places-a-module-constant](places-a-module-constant.kav) | places | positive | a module constant |
| [mix-a-key-of-a-dict](mix-a-key-of-a-dict.kav) | mix | positive | the key of a dict of sessions |
| n/a | edges | | no arguments; a new token each time is in conformance [crypto-random-bytes-and-tokens-are-new-each-time](../../../conformance/14-standard-library/crypto-random-bytes-and-tokens-are-new-each-time.kav) |
| [misuse-a-length-for-a-token](misuse-a-length-for-a-token.kav) | misuse | negative | a length given |
| n/a | fails | | the spec names no failure |
| [recipes-a-password-reset-link](recipes-a-password-reset-link.kav) | recipes | positive | a reset link |
| [recipes-a-session-store](recipes-a-session-store.kav) | recipes | positive | session tokens in a dict, removed at sign-out |
| [recipes-invite-links](recipes-invite-links.kav) | recipes | positive | a token for each invite, all different and URL-safe |
| n/a | stages | | no `require` and no sized result: the result is the same whether its values are known while compiling or worked out while running |
