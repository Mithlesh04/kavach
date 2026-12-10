# string.capitalize

`s.capitalize() -> String`: `s` with its first character in upper case, the rest kept. Spec [14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md).

Conformance: [text-capitalize-changes-only-the-first-character](../../../conformance/14-standard-library/text-capitalize-changes-only-the-first-character.kav).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-first-letter](basic-first-letter.kav) | basic | positive | capitalize puts the first character in upper case and keeps the rest. |
| n/a | forms | | One way to write it: a method call |
| n/a | layout | | Made by the tool from the other cases; no line break changes what it means |
| [inputs-parameter](inputs-parameter.kav) | inputs | positive | capitalize works on a parameter. |
| n/a | types | | It takes and gives fixed types, with no generics |
| [nest-in-a-template](nest-in-a-template.kav) | nest | positive | capitalize is called inside a template. |
| [chain-after-lower](chain-after-lower.kav) | chain | positive | capitalize after lower gives a name with only its first letter in capitals. |
| n/a | places | | It works the same wherever it is written; the recipes case puts it in a function |
| [mix-words-match-and-records.cases.toml](mix-words-match-and-records.cases.toml) | mix | positive, 6 rows | capitalize on words in a template, in match arms on text, through ?. on a dict's get, in a record's method, after find, and with a named default |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 6 rows | one row per case; each row says what it shows |
| [misuse-british-spelling](misuse-british-spelling.kav) | misuse | negative | The method is spelled capitalize; capitalise is not a method. |
| n/a | fails | | It never fails: every text gives a result (14.2) |
| [recipes-status-label](recipes-status-label.kav) | recipes | positive | Turn a status code written in snake_case into a label for the screen. |
| [recipes-form-error-messages](recipes-form-error-messages.kav) | recipes | positive | Turn a form's problems into sentences that start with a capital letter. |
| [recipes-greet-by-handle](recipes-greet-by-handle.kav) | recipes | positive | Greet each user by the first part of their handle, capitalized, in their language. |
| n/a | stages | | The spec gives no check while compiling for it: a call on literals runs as one on values worked out (14.2) |
