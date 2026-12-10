# char.is_letter

`c.is_letter() -> Bool`: whether `c` is a letter in any script (Unicode's `Alphabetic`). Spec [14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md).

Conformance: [a-char-says-what-kind-it-is](../../../conformance/14-standard-library/a-char-says-what-kind-it-is.kav).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-small-letter](basic-small-letter.kav) | basic | positive | is_letter is true for a letter. |
| n/a | forms | | One way to write it: a method call |
| n/a | layout | | Made by the tool from the other cases; no line break changes what it means |
| [inputs-parameter](inputs-parameter.kav) | inputs | positive | is_letter counts the letters of a parameter. |
| n/a | types | | It takes a Char and gives a Bool |
| [nest-in-a-filter](nest-in-a-filter.kav) | nest | positive | is_letter is the test inside a filter. |
| [chain-after-index](chain-after-index.kav) | chain | positive | is_letter is called on the first character of a text. |
| n/a | places | | It works the same wherever it is written; the recipes case puts it in a function |
| [mix-guards-in-a-match](mix-guards-in-a-match.kav) | mix | positive | is_letter and is_digit are guards in a match on a Char. |
| [mix-text-records-and-dicts.cases.toml](mix-text-records-and-dicts.cases.toml) | mix | positive, 6 rows | is_letter in a lines loop with continue, a match on text with a guard, find in a template, a record method, a dict keyed by text, a spawned task |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 6 rows | one row per case; each row says what it shows |
| [misuse-other-name](misuse-other-name.kav) | misuse | negative | The method is is_letter; is_alpha is not a method. |
| n/a | fails | | It never fails: every Char gives a Bool (14.2) |
| [recipes-shelf-letter](recipes-shelf-letter.kav) | recipes | positive | File a name under its first letter, skipping marks before it, or under # when it has none. |
| [recipes-check-person-names](recipes-check-person-names.kav) | recipes | positive | Accept names made of letters in any script, spaces, hyphens and apostrophes, and name the first other character. |
| [recipes-word-length-histogram](recipes-word-length-histogram.kav) | recipes | positive | Draw a histogram of word lengths, counting only letters so punctuation doesn't count. |
| n/a | stages | | The spec gives no check while compiling for it: a call on literals runs as one on values worked out (14.2) |
