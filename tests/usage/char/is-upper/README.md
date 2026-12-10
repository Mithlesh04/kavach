# char.is_upper

`c.is_upper() -> Bool`: whether `c` is an upper-case letter; a character with no case is neither upper nor lower. Spec [14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md).

Conformance: [a-char-says-what-kind-it-is](../../../conformance/14-standard-library/a-char-says-what-kind-it-is.kav).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-capital](basic-capital.kav) | basic | positive | is_upper is true for a capital letter. |
| n/a | forms | | One way to write it: a method call |
| n/a | layout | | Made by the tool from the other cases; no line break changes what it means |
| [inputs-parameter](inputs-parameter.kav) | inputs | positive | is_upper counts the capitals of a parameter. |
| n/a | types | | It takes a Char and gives a Bool |
| [nest-in-a-filter](nest-in-a-filter.kav) | nest | positive | is_upper is the test inside a filter, to make initials. |
| [chain-after-index](chain-after-index.kav) | chain | positive | is_upper is called on the first character of a name. |
| n/a | places | | It works the same wherever it is written; the recipes case puts it in a function |
| [mix-text-tuples-and-unions.cases.toml](mix-text-tuples-and-unions.cases.toml) | mix | positive, 6 rows | is_upper in a lines loop, a match on text with a guard, a ?. chain from a dict, a tuple taken apart, union variants, find_index with if let |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | one row per case; each row says what it shows |
| [misuse-other-name](misuse-other-name.kav) | misuse | negative | The method is is_upper; is_capital is not a method. |
| n/a | fails | | It never fails: every Char gives a Bool (14.2) |
| [recipes-split-camel-case](recipes-split-camel-case.kav) | recipes | positive | Turn a camelCase name into words for a label. |
| [recipes-find-acronyms](recipes-find-acronyms.kav) | recipes | positive | List the acronyms of a text: words of two or more capital letters, each once. |
| [recipes-check-sentence-starts](recipes-check-sentence-starts.kav) | recipes | positive | Point out the sentences of a text that don't start with a capital letter. |
| n/a | stages | | The spec gives no check while compiling for it: a call on literals runs as one on values worked out (14.2) |
