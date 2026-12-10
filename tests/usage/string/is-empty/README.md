# string.is_empty

`s.is_empty() -> Bool`: whether `s` has no characters. Spec [14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md).

Conformance: [text-counts-characters-in-any-script](../../../conformance/14-standard-library/text-counts-characters-in-any-script.kav).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-empty-text](basic-empty-text.kav) | basic | positive | is_empty is true for text with no characters. |
| n/a | forms | | One way to write it: a method call |
| n/a | layout | | Made by the tool from the other cases; no line break changes what it means |
| [inputs-parameter-and-slice](inputs-parameter-and-slice.kav) | inputs | positive | is_empty works on a parameter and on a slice's result. |
| n/a | types | | It takes and gives fixed types, with no generics |
| [nest-in-a-filter](nest-in-a-filter.kav) | nest | positive | is_empty is used inside a filter's lambda to drop empty text. |
| [chain-after-trim](chain-after-trim.kav) | chain | positive | is_empty after trim tells text of only spaces. |
| n/a | places | | It works the same wherever it is written; the recipes case puts it in a function |
| [mix-loops-match-and-defaults.cases.toml](mix-loops-match-and-defaults.cases.toml) | mix | positive, 6 rows | is_empty in a loop over lines with continue, in a match guard, through ?. on a dict's get, with a named default, in any and all lambdas, and in a while loop |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | one row per case; each row says what it shows |
| [misuse-stored-as-int](misuse-stored-as-int.kav) | misuse | negative | is_empty gives a Bool, which can't be stored as an Int. |
| n/a | fails | | It never fails: every text gives a result (14.2) |
| [recipes-default-name](recipes-default-name.kav) | recipes | positive | Show a default name when a form field is left empty or only spaces. |
| [recipes-full-name](recipes-full-name.kav) | recipes | positive | Make each person's full name from the parts they filled in, with one space between. |
| [recipes-query-string](recipes-query-string.kav) | recipes | positive | Build a URL's query string, leaving out the parameters that have no value. |
| n/a | stages | | The spec gives no check while compiling for it: a call on literals runs as one on values worked out (14.2) |
