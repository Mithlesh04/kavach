# string.trim

`s.trim() -> String`: `s` without the white space at both ends. Spec [14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-spaces-both-ends](basic-spaces-both-ends.kav) | basic | positive | trim takes the spaces off both ends. |
| n/a | forms | | One way to write it: a method call |
| n/a | layout | | Made by the tool from the other cases; no line break changes what it means |
| [inputs-parameter](inputs-parameter.kav) | inputs | positive | trim cleans a field given to a function, tabs and line breaks too. |
| n/a | types | | It takes and gives fixed types, with no generics |
| [nest-in-a-comparison](nest-in-a-comparison.kav) | nest | positive | trim is compared with == to accept input typed with spaces. |
| [chain-then-lower](chain-then-lower.kav) | chain | positive | lower after trim cleans and folds text in one chain. |
| [places-module-constant](places-module-constant.kav) | places | positive | trim is used in a module constant. |
| [mix-input.cases.toml](mix-input.cases.toml) | mix | positive, 7 rows | in a loop over lines, a match giving a Bool?, dict get, record fields, fail, try and catch, all with examples, ?. on get |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 6 rows | one row per case; each row says what it shows |
| [misuse-characters-to-trim](misuse-characters-to-trim.kav) | misuse | negative | trim takes no characters to remove, as Python's strip does; remove_prefix and remove_suffix take text off. |
| n/a | fails | | It never fails: every text gives a result (14.2) |
| [recipes-read-tags](recipes-read-tags.kav) | recipes | positive | Read tags typed with spaces around the commas, dropping empty ones. |
| [recipes-read-an-env-file](recipes-read-an-env-file.kav) | recipes | positive | Read a .env file into a dict, trimming spaces around keys and values and skipping comments. |
| [recipes-tally-survey-answers](recipes-tally-survey-answers.kav) | recipes | positive | Tally a survey's answers typed with stray spaces and capitals, and name the most common. |
| n/a | stages | | The spec gives no check while compiling for it: a call on literals runs as one on values worked out (14.2) |
