# string.title

`s.title() -> String`: each word of `s`, as `words()` finds them, with its first character in upper case and the rest in lower case. Spec [14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md).

Conformance: [text-title-and-words-in-any-script](../../../conformance/14-standard-library/text-title-and-words-in-any-script.kav).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-two-words](basic-two-words.kav) | basic | positive | title puts each word's first letter in upper case. |
| n/a | forms | | One way to write it: a method call |
| n/a | layout | | Made by the tool from the other cases; no line break changes what it means |
| [inputs-variable](inputs-variable.kav) | inputs | positive | title works on a variable holding a book's name. |
| n/a | types | | It takes and gives fixed types, with no generics |
| [nest-in-a-map](nest-in-a-map.kav) | nest | positive | title is called inside map's lambda for a list of names. |
| [chain-after-trim](chain-after-trim.kav) | chain | positive | title works on what trim gives. |
| n/a | places | | It works the same wherever it is written; the recipes case puts it in a function |
| [mix-names.cases.toml](mix-names.cases.toml) | mix | positive, 7 rows | in a loop over lines, a dict key, a match, a method with if let, sort_by, a union payload, an example line |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 6 rows | one row per case; each row says what it shows |
| [misuse-other-name](misuse-other-name.kav) | misuse | negative | The method is title; title_case is not a method. |
| n/a | fails | | It never fails: every text gives a result (14.2) |
| [recipes-clean-a-name](recipes-clean-a-name.kav) | recipes | positive | Clean up a name typed with extra spaces and odd capitals before saving it. |
| [recipes-headline-from-a-slug](recipes-headline-from-a-slug.kav) | recipes | positive | Turn a blog post's URL slug back into a headline for its card. |
| [recipes-city-list](recipes-city-list.kav) | recipes | positive | Make a clean list of the cities customers typed, each once, in alphabetical order. |
| n/a | stages | | The spec gives no check while compiling for it: a call on literals runs as one on values worked out (14.2) |
