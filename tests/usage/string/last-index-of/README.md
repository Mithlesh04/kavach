# string.last_index_of

`s.last_index_of(part: String) -> Int?`: the character position of the last `part`, or `none`; an empty `part` is found at the end, at `s.len()`. Spec [14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md).

Conformance: [text-index-of-counts-characters](../../../conformance/14-standard-library/text-index-of-counts-characters.kav).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-last-slash](basic-last-slash.kav) | basic | positive | last_index_of gives the position of the last match. |
| n/a | forms | | One way to write it: a method call |
| n/a | layout | | Made by the tool from the other cases; no line break changes what it means |
| [inputs-parameter](inputs-parameter.kav) | inputs | positive | last_index_of finds the last dot of a file name given to a function. |
| n/a | types | | It takes and gives fixed types, with no generics |
| [nest-in-a-comparison](nest-in-a-comparison.kav) | nest | positive | last_index_of and index_of are compared to tell whether a part appears once. |
| [chain-after-lower](chain-after-lower.kav) | chain | positive | last_index_of works on what lower gives. |
| n/a | places | | It works the same wherever it is written; the recipes case puts it in a function |
| [mix-records-match-and-constants.cases.toml](mix-records-match-and-constants.cases.toml) | mix | positive, 6 rows | last_index_of in a record's method with if let, in a match on its optional, with ?? on lines, in a filter lambda, in a loop over a dict, and on a module constant |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | one row per case; each row says what it shows |
| [misuse-no-part](misuse-no-part.kav) | misuse | negative | last_index_of needs the part to look for. |
| n/a | fails | | It never fails: every text gives a result (14.2) |
| [recipes-file-name-of-a-path](recipes-file-name-of-a-path.kav) | recipes | positive | Get a file's name from a path: the text after the last slash. |
| [recipes-count-file-types](recipes-count-file-types.kav) | recipes | positive | Count the files of a folder by their extension, the text after the last dot. |
| [recipes-preview-at-a-word](recipes-preview-at-a-word.kav) | recipes | positive | Shorten a post's preview at the last whole word that fits, adding three dots. |
| n/a | stages | | The spec gives no check while compiling for it: a call on literals runs as one on values worked out (14.2) |
