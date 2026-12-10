# str-view.ends_with

`v.ends_with(text) -> Bool`: whether the view ends with `text`. Spec [2.18](../../../../docs/spec/02-types/18-text-views.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic.cases.toml](../basic.cases.toml) | basic | positive, row `ends-with` | a view ends with a word |
| n/a | forms | | One way to write it: a method call |
| n/a | layout | | Made by the tool from the other cases; no line break changes what it means |
| [inputs.cases.toml](../inputs.cases.toml) | inputs | positive, row `ends-with-a-call` | a `String` from a call |
| n/a | types | | It takes and gives fixed types (2.18), with no generics |
| [nest.cases.toml](../nest.cases.toml) | nest | positive, row `ends-with` | the condition of an `if` |
| n/a | chain | | It gives a `Bool`, which has no methods to chain; the nest case uses it in a condition |
| n/a | places | | A method call is an expression and goes wherever its view does; the places cases show a view in a task, a lambda and a list |
| n/a | mix | | Nothing it does depends on another feature; the recipes combine it with others |
| [edges.cases.toml](../edges.cases.toml) | edges | positive, 2 rows `ends-with-…` | case matters, Devanagari |
| [misuse.cases.toml](../misuse.cases.toml) | misuse | negative, row `ends-with` | a number |
| n/a | fails | | It never fails (2.18) |
| [recipes-pick-images](recipes-pick-images.kav) | recipes | positive | image files picked by their ending |
| [recipes-count-files-by-kind](recipes-count-files-by-kind.kav) | recipes | positive | files counted by how their names end |
| [recipes-questions-in-a-chat](recipes-questions-in-a-chat.kav) | recipes | positive | questions found by their last character |
| n/a | stages | | The spec gives no check while compiling for it: a call on literals runs as one on values worked out (2.18) |
