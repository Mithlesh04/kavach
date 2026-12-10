# string.upper

`s.upper() -> String`: `s` in capital letters; one character may become two (`ß` is `SS`). Spec [14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md).

Conformance: [text-upper-is-not-a-number-method](../../../conformance/14-standard-library/text-upper-is-not-a-number-method.kav).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-small-letters](basic-small-letters.kav) | basic | positive | upper gives the text in capital letters. |
| n/a | forms | | One way to write it: a method call |
| n/a | layout | | Made by the tool from the other cases; no line break changes what it means |
| [inputs-parameter-and-expression](inputs-parameter-and-expression.kav) | inputs | positive | upper works on a parameter and on text joined with +. |
| n/a | types | | It takes and gives fixed types, with no generics |
| [nest-in-a-comparison](nest-in-a-comparison.kav) | nest | positive | upper is compared with == to match text without caring about case. |
| [chain-split-map-join](chain-split-map-join.kav) | chain | positive | upper is applied to each word of a split, and the words are joined again. |
| [places-in-a-match-arm](places-in-a-match-arm.kav) | places | positive | upper is used in a match arm to make a label. |
| [mix-labels.cases.toml](mix-labels.cases.toml) | mix | positive, 8 rows | in a loop over words and over chars, a dict key, a match, frozen records, ?. in map, sort_by, an example line |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 8 rows | one row per case; each row says what it shows |
| [misuse-on-a-char](misuse-on-a-char.kav) | misuse | negative | upper is a method of text, not of Char: a character is turned into text first. |
| n/a | fails | | It never fails: every text gives a result (14.2) |
| [recipes-country-code](recipes-country-code.kav) | recipes | positive | Turn what a user typed into a country code. |
| [recipes-airport-codes](recipes-airport-codes.kav) | recipes | positive | Check airport codes typed by users: three letters, kept in capitals. |
| [recipes-loud-errors](recipes-loud-errors.kav) | recipes | positive | Show log entries with errors in capitals so they stand out on a console. |
| n/a | stages | | The spec gives no check while compiling for it: a call on literals runs as one on values worked out (14.2) |
