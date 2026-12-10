# string.len

`s.len() -> Int`: how many characters `s` has, counted as `Char`s, not bytes. Spec [14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md).

Conformance: [text-counts-characters-in-any-script](../../../conformance/14-standard-library/text-counts-characters-in-any-script.kav).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-count-characters](basic-count-characters.kav) | basic | positive | len gives how many characters a text has. |
| n/a | forms | | One way to write it: a method call |
| n/a | layout | | Made by the tool from the other cases; no line break changes what it means |
| [inputs-variable-and-call](inputs-variable-and-call.kav) | inputs | positive | len works on text from a variable and on the text a function gives back. |
| n/a | types | | It takes and gives fixed types, with no generics |
| [nest-in-a-condition](nest-in-a-condition.kav) | nest | positive | len is compared inside an if to check a password's length. |
| [chain-after-trim](chain-after-trim.kav) | chain | positive | len counts what is left after trim. |
| [places-in-a-contract](places-in-a-contract.kav) | places | positive | len is used in a require contract of a function. |
| [mix-match-dicts-and-tasks.cases.toml](mix-match-dicts-and-tasks.cases.toml) | mix | positive, 7 rows | len as a sort key, in a match with a range arm, in map_values, on words in a template, with fail and catch, through ?. on a dict, and in a spawned task |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 7 rows | one row per case; each row says what it shows |
| [misuse-len-as-a-function](misuse-len-as-a-function.kav) | misuse | negative | len is a method: len(text), as Python writes it, isn't Kavach. |
| n/a | fails | | It never fails: every text gives a result (14.2) |
| [recipes-fit-a-column](recipes-fit-a-column.kav) | recipes | positive | Cut a long title to fit a column, ending it with three dots. |
| [recipes-table-column-widths](recipes-table-column-widths.kav) | recipes | positive | Print a table whose columns are as wide as their longest cell. |
| [recipes-status-length](recipes-status-length.kav) | recipes | positive | Check a status update against a 20-character limit, saying how much room is left or how much to cut. |
| n/a | stages | | The spec gives no check while compiling for it: a call on literals runs as one on values worked out (14.2) |
