# string.ends_with

`s.ends_with(part: String) -> Bool`: whether `s` ends with `part`. An empty `part` is at the end of every text. Spec [14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-file-extension](basic-file-extension.kav) | basic | positive | ends_with tells whether text ends with a part. |
| n/a | forms | | One way to write it: a method call |
| n/a | layout | | Made by the tool from the other cases; no line break changes what it means |
| [inputs-parameter](inputs-parameter.kav) | inputs | positive | ends_with takes its part from a parameter. |
| [types-char-part](types-char-part.kav) | types | positive | ends_with takes a Char too |
| [nest-in-a-filter](nest-in-a-filter.kav) | nest | positive | ends_with is the test inside a filter. |
| [chain-after-lower](chain-after-lower.kav) | chain | positive | ends_with after lower checks an extension whatever its case. |
| n/a | places | | It works the same wherever it is written; the recipes case puts it in a function |
| [mix-lines-match-and-errors.cases.toml](mix-lines-match-and-errors.cases.toml) | mix | positive, 6 rows | ends_with in a loop over lines, in match guards with or, through ?. on a dict's get, in count lambdas, in an if expression on words, and with fail and catch |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 7 rows | one row per case; each row says what it shows |
| [misuse-list-of-endings](misuse-list-of-endings.kav) | misuse | negative | ends_with takes text: a list of endings is not one part. |
| n/a | fails | | It never fails: every text gives a result (14.2) |
| [recipes-pick-image-files](recipes-pick-image-files.kav) | recipes | positive | Pick the image files out of a folder listing, whatever the case of their extension. |
| [recipes-content-type](recipes-content-type.kav) | recipes | positive | Pick the content type of each file a server sends from its name's ending. |
| [recipes-join-url-parts](recipes-join-url-parts.kav) | recipes | positive | Join a base URL and a path with exactly one slash between them. |
| n/a | stages | | The spec gives no check while compiling for it: a call on literals runs as one on values worked out (14.2) |
