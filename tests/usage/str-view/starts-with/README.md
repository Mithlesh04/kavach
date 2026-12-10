# str-view.starts_with

`v.starts_with(text) -> Bool`: whether the view begins with `text`. Spec [2.18](../../../../docs/spec/02-types/18-text-views.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic.cases.toml](../basic.cases.toml) | basic | positive, row `starts-with` | a view begins with a word |
| n/a | forms | | One way to write it: a method call |
| n/a | layout | | Made by the tool from the other cases; no line break changes what it means |
| [inputs.cases.toml](../inputs.cases.toml) | inputs | positive, row `starts-with-a-slice-of-text` | a `String` made by a slice |
| n/a | types | | It takes and gives fixed types (2.18), with no generics |
| [nest.cases.toml](../nest.cases.toml) | nest | positive, row `starts-with` | the test of a filter |
| n/a | chain | | It gives a `Bool`, which has no methods to chain; the nest case uses it in a condition |
| n/a | places | | A method call is an expression and goes wherever its view does; the places cases show a view in a task, a lambda and a list |
| n/a | mix | | Nothing it does depends on another feature; the recipes combine it with others |
| [edges.cases.toml](../edges.cases.toml) | edges | positive, 2 rows `starts-with-…` | the whole text, longer text |
| [misuse.cases.toml](../misuse.cases.toml) | misuse | negative, row `starts-with` | a list of texts |
| n/a | fails | | It never fails (2.18) |
| [recipes-settings-without-comments](recipes-settings-without-comments.kav) | recipes | positive | comment lines left out |
| [recipes-route-chat-commands](recipes-route-chat-commands.kav) | recipes | positive | messages routed by how they start |
| [recipes-lines-added-and-removed-in-a-diff](recipes-lines-added-and-removed-in-a-diff.kav) | recipes | positive | a diff's lines counted by their first character |
| n/a | stages | | The spec gives no check while compiling for it: a call on literals runs as one on values worked out (2.18) |
