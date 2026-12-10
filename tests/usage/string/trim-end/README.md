# string.trim_end

`s.trim_end() -> String`: `s` without the white space at its end. Spec [14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md).

Conformance: [text-trim-start-and-end-take-tabs-and-line-breaks](../../../conformance/14-standard-library/text-trim-start-and-end-take-tabs-and-line-breaks.kav).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-spaces-at-end](basic-spaces-at-end.kav) | basic | positive | trim_end takes the spaces off the end only. |
| n/a | forms | | One way to write it: a method call |
| n/a | layout | | Made by the tool from the other cases; no line break changes what it means |
| [inputs-parameter](inputs-parameter.kav) | inputs | positive | trim_end takes a Windows line ending off a line given to a function. |
| n/a | types | | It takes and gives fixed types, with no generics |
| [nest-in-a-comparison](nest-in-a-comparison.kav) | nest | positive | trim_end is compared with == inside a print. |
| [chain-then-split](chain-then-split.kav) | chain | positive | split after trim_end still keeps the empty part a last separator leaves. |
| n/a | places | | It works the same wherever it is written; the recipes case puts it in a function |
| [mix-line-ends.cases.toml](mix-line-ends.cases.toml) | mix | positive, 7 rows | in a loop over lines, a match on the last Char, a loop over a dict, sum, a record's method, ?. on last, an example line |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | one row per case; each row says what it shows |
| [misuse-extra-argument](misuse-extra-argument.kav) | misuse | negative | trim_end takes no argument. |
| n/a | fails | | It never fails: every text gives a result (14.2) |
| [recipes-clean-line-ends](recipes-clean-line-ends.kav) | recipes | positive | Take the spaces and tabs off the end of every line of a text before saving it. |
| [recipes-compare-ignoring-trailing-spaces](recipes-compare-ignoring-trailing-spaces.kav) | recipes | positive | Compare two versions of a file line by line, ignoring spaces left at the ends of lines. |
| [recipes-read-fixed-width-rows](recipes-read-fixed-width-rows.kav) | recipes | positive | Read rows of a fixed-width file, taking the padding off the end of each field. |
| n/a | stages | | The spec gives no check while compiling for it: a call on literals runs as one on values worked out (14.2) |
