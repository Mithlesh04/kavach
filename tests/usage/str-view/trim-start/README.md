# str-view.trim_start

`v.trim_start() -> StrView`: the view without the spaces at its start, as a view. Spec [2.18](../../../../docs/spec/02-types/18-text-views.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic.cases.toml](../basic.cases.toml) | basic | positive, row `trim-start` | the start only |
| n/a | forms | | One way to write it: a method call |
| n/a | layout | | Made by the tool from the other cases; no line break changes what it means |
| [inputs.cases.toml](../inputs.cases.toml) | inputs | positive, row `trim-start-of-a-slice` | a slice of a view |
| n/a | types | | It takes and gives fixed types (2.18), with no generics |
| [nest.cases.toml](../nest.cases.toml) | nest | positive, row `trim-start` | its length inside a subtraction |
| [chain.cases.toml](../chain.cases.toml) | chain | positive, row `trim-start` | then `starts_with` |
| n/a | places | | A method call is an expression and goes wherever its view does; the places cases show a view in a task, a lambda and a list |
| n/a | mix | | Nothing it does depends on another feature; the recipes combine it with others |
| [edges.cases.toml](../edges.cases.toml) | edges | positive, 2 rows `trim-start-…` | the end kept, an empty view |
| [misuse.cases.toml](../misuse.cases.toml) | misuse | negative, row `trim-start` | a count given |
| n/a | fails | | It never fails (2.18) |
| [recipes-indent-of-each-line](recipes-indent-of-each-line.kav) | recipes | positive | the indent of each line |
| [recipes-commands-from-a-transcript](recipes-commands-from-a-transcript.kav) | recipes | positive | commands picked from a transcript |
| [recipes-depth-of-quoted-replies](recipes-depth-of-quoted-replies.kav) | recipes | positive | how deep each reply is quoted |
| n/a | stages | | The spec gives no check while compiling for it: a call on literals runs as one on values worked out (2.18) |
