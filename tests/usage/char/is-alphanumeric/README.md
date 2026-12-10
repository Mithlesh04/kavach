# char.is_alphanumeric

`c.is_alphanumeric() -> Bool`: whether `c` is a letter, or a digit from `0` to `9`. Spec [14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md).

Conformance: [a-char-says-what-kind-it-is](../../../conformance/14-standard-library/a-char-says-what-kind-it-is.kav).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-letter](basic-letter.kav) | basic | positive | is_alphanumeric is true for a letter or a digit. |
| n/a | forms | | One way to write it: a method call |
| n/a | layout | | Made by the tool from the other cases; no line break changes what it means |
| [inputs-parameter](inputs-parameter.kav) | inputs | positive | is_alphanumeric checks each character of a user name given to a function. |
| n/a | types | | It takes a Char and gives a Bool |
| [nest-in-a-count](nest-in-a-count.kav) | nest | positive | not is_alphanumeric is the test inside a count. |
| [chain-after-index](chain-after-index.kav) | chain | positive | is_alphanumeric is called on a character read by index. |
| n/a | places | | It works the same wherever it is written; the recipes case puts it in a function |
| [mix-text-records-and-tasks.cases.toml](mix-text-records-and-tasks.cases.toml) | mix | positive, 6 rows | is_alphanumeric in a words loop, a match guard given to map, a match on an Int?, a dict printed whole, ?. on a record field, a spawned task |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | one row per case; each row says what it shows |
| [misuse-on-text](misuse-on-text.kav) | misuse | negative | is_alphanumeric is a Char method: text is checked through its chars. |
| n/a | fails | | It never fails: every Char gives a Bool (14.2) |
| [recipes-compact-code](recipes-compact-code.kav) | recipes | positive | Keep only the letters and digits of a code typed with dashes and spaces. |
| [recipes-column-identifiers](recipes-column-identifiers.kav) | recipes | positive | Turn spreadsheet column headers into identifiers: small letters and digits, one _ between words. |
| [recipes-password-strength](recipes-password-strength.kav) | recipes | positive | Rate passwords by mixing letters and digits, having a symbol, and length. |
| n/a | stages | | The spec gives no check while compiling for it: a call on literals runs as one on values worked out (14.2) |
