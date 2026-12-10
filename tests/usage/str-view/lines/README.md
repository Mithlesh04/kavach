# str-view.lines

`v.lines() -> [StrView]`: the view's lines, without their line ends, as views. Spec [2.18](../../../../docs/spec/02-types/18-text-views.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic.cases.toml](../basic.cases.toml) | basic | positive, row `lines` | two lines |
| n/a | forms | | One way to write it: a method call |
| n/a | layout | | Made by the tool from the other cases; no line break changes what it means |
| [inputs.cases.toml](../inputs.cases.toml) | inputs | positive, row `lines-of-a-template` | a view of a template's text |
| n/a | types | | It takes and gives fixed types (2.18), with no generics |
| [nest.cases.toml](../nest.cases.toml) | nest | positive, row `lines` | the last line read with `#1` |
| [chain.cases.toml](../chain.cases.toml) | chain | positive, row `lines` | then `map` |
| n/a | places | | A method call is an expression and goes wherever its view does; the places cases show a view in a task, a lambda and a list |
| n/a | mix | | Nothing it does depends on another feature; the recipes combine it with others |
| [edges.cases.toml](../edges.cases.toml) | edges | positive, 2 rows `lines-…` | one line, an empty line in the middle |
| [misuse.cases.toml](../misuse.cases.toml) | misuse | negative, row `lines` | a separator given |
| n/a | fails | | It never fails (2.18) |
| [recipes-error-lines-of-a-log](recipes-error-lines-of-a-log.kav) | recipes | positive | the messages of a log's ERROR lines |
| [recipes-count-log-levels](recipes-count-log-levels.kav) | recipes | positive | log lines counted by level |
| [recipes-number-the-lines](recipes-number-the-lines.kav) | recipes | positive | lines shown with their numbers |
| n/a | stages | | The spec gives no check while compiling for it: a call on literals runs as one on values worked out (2.18) |
