# string.remove_prefix

`s.remove_prefix(p: String) -> String`: `s` without `p`, a `String` or a `Char`, at its start, once; `s` itself when it doesn't start with `p`. Spec [14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md).

Conformance: [text-remove-prefix-takes-one-copy](../../../conformance/14-standard-library/text-remove-prefix-takes-one-copy.kav).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-hash-tag](basic-hash-tag.kav) | basic | positive | remove_prefix takes a part off the start of text. |
| n/a | forms | | One way to write it: a method call |
| n/a | layout | | Made by the tool from the other cases; no line break changes what it means |
| [inputs-constant](inputs-constant.kav) | inputs | positive | remove_prefix takes its part from a constant, to find a URL's host. |
| [types-char-part](types-char-part.kav) | types | positive | remove_prefix takes a Char, as contains does, to take one character off the start. |
| [nest-in-a-map](nest-in-a-map.kav) | nest | positive | remove_prefix is called inside map's lambda. |
| [chain-then-lower](chain-then-lower.kav) | chain | positive | lower works on what remove_prefix gives. |
| n/a | places | | It works the same wherever it is written; the recipes case puts it in a function |
| [mix-markers.cases.toml](mix-markers.cases.toml) | mix | positive, 7 rows | in a match on a Char, a loop over words, a dict key, ?. on optionals, record fields in lambdas, a union payload, a frozen list |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | one row per case; each row says what it shows |
| [misuse-number-part](misuse-number-part.kav) | misuse | negative | remove_prefix takes text, not a number. |
| n/a | fails | | It never fails: every text gives a result (14.2) |
| [recipes-bearer-token](recipes-bearer-token.kav) | recipes | positive | Read the token from an Authorization header, or none when it isn't a Bearer token. |
| [recipes-chat-commands](recipes-chat-commands.kav) | recipes | positive | Run the chat messages that are commands, written after a `!`. |
| [recipes-relative-paths](recipes-relative-paths.kav) | recipes | positive | Show the files under a project's root relative to it, and mark the ones outside. |
| n/a | stages | | The spec gives no check while compiling for it: a call on literals runs as one on values worked out (14.2) |
