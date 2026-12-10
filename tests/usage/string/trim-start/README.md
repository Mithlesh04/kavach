# string.trim_start

`s.trim_start() -> String`: `s` without the white space at its start. Spec [14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md).

Conformance: [text-trim-start-and-end-take-tabs-and-line-breaks](../../../conformance/14-standard-library/text-trim-start-and-end-take-tabs-and-line-breaks.kav).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-spaces-at-start](basic-spaces-at-start.kav) | basic | positive | trim_start takes the spaces off the start only. |
| n/a | forms | | One way to write it: a method call |
| n/a | layout | | Made by the tool from the other cases; no line break changes what it means |
| [inputs-variable](inputs-variable.kav) | inputs | positive | trim_start works on a line of code held in a variable. |
| n/a | types | | It takes and gives fixed types, with no generics |
| [nest-count-indentation](nest-count-indentation.kav) | nest | positive | trim_start's length is subtracted from the line's to count its indentation. |
| [chain-read-a-heading](chain-read-a-heading.kav) | chain | positive | trim_start, remove_prefix and trim_start again read a Markdown heading. |
| n/a | places | | It works the same wherever it is written; the recipes case puts it in a function |
| [mix-indentation.cases.toml](mix-indentation.cases.toml) | mix | positive, 7 rows | before a match on a Char, a dict key, find with ?., record fields, sort_by, a named default, a spawned task |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | one row per case; each row says what it shows |
| [misuse-extra-argument](misuse-extra-argument.kav) | misuse | negative | trim_start takes no argument. |
| n/a | fails | | It never fails: every text gives a result (14.2) |
| [recipes-outline-depth](recipes-outline-depth.kav) | recipes | positive | Read how deep each item of an outline is from its indentation. |
| [recipes-flatten-nested-settings](recipes-flatten-nested-settings.kav) | recipes | positive | Flatten indented settings into dotted keys, reading each line's depth from its indentation. |
| [recipes-quote-depth](recipes-quote-depth.kav) | recipes | positive | Find how deeply each line of an email reply is quoted, and its text without the markers. |
| n/a | stages | | The spec gives no check while compiling for it: a call on literals runs as one on values worked out (14.2) |
