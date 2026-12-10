# char.is_lower

`c.is_lower() -> Bool`: whether `c` is a lower-case letter. Spec [14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md).

Conformance: [a-char-says-what-kind-it-is](../../../conformance/14-standard-library/a-char-says-what-kind-it-is.kav).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-small-letter](basic-small-letter.kav) | basic | positive | is_lower is true for a small letter. |
| n/a | forms | | One way to write it: a method call |
| n/a | layout | | Made by the tool from the other cases; no line break changes what it means |
| [inputs-from-a-loop](inputs-from-a-loop.kav) | inputs | positive | is_lower takes a Char from a loop over a parameter's characters. |
| n/a | types | | It takes a Char and gives a Bool |
| [nest-in-an-any](nest-in-an-any.kav) | nest | positive | is_lower is the test inside an any. |
| [chain-after-index](chain-after-index.kav) | chain | positive | is_lower is called on the last character of a text. |
| n/a | places | | It works the same wherever it is written; the recipes case puts it in a function |
| [mix-text-records-and-frozen.cases.toml](mix-text-records-and-frozen.cases.toml) | mix | positive, 6 rows | is_lower in a words loop, match guards mapped, any inside find with ??, a record method, a dict keyed by text, a frozen list |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | one row per case; each row says what it shows |
| [misuse-on-text](misuse-on-text.kav) | misuse | negative | is_lower is a Char method: text is checked through its chars. |
| n/a | fails | | It never fails: every Char gives a Bool (14.2) |
| [recipes-strong-password](recipes-strong-password.kav) | recipes | positive | Accept a password of at least 8 characters with a small letter and a capital. |
| [recipes-detect-shouting](recipes-detect-shouting.kav) | recipes | positive | Flag chat messages written all in capitals, once they have at least two letters. |
| [recipes-css-class-names](recipes-css-class-names.kav) | recipes | positive | Sort CSS class names into the ones that follow the house style and the ones to rename. |
| n/a | stages | | The spec gives no check while compiling for it: a call on literals runs as one on values worked out (14.2) |
