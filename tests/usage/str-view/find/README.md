# str-view.find

`v.find(text) -> Int?`: where `text` first starts in the view, in characters, counted from the view's own start; `none` when it isn't there. Spec [2.18](../../../../docs/spec/02-types/18-text-views.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic.cases.toml](../basic.cases.toml) | basic | positive, row `find` | where a word starts |
| n/a | forms | | One way to write it: a method call |
| n/a | layout | | Made by the tool from the other cases; no line break changes what it means |
| [inputs.cases.toml](../inputs.cases.toml) | inputs | positive, row `find-text-from-a-call` | text from a call's result |
| n/a | types | | It takes and gives fixed types (2.18), with no generics |
| [nest.cases.toml](../nest.cases.toml) | nest | positive, row `find` | the start of a slice |
| n/a | chain | | It gives an `Int?`; the nest case uses it, with a default, as the start of a slice |
| n/a | places | | A method call is an expression and goes wherever its view does; the places cases show a view in a task, a lambda and a list |
| [mix-if-let](mix-if-let.kav) | mix | positive | with `if let` on the position |
| [edges.cases.toml](../edges.cases.toml) | edges | positive, 4 rows `find-…` | missing, the first of two, Devanagari, inside a slice |
| [misuse.cases.toml](../misuse.cases.toml) | misuse | negative, row `find` | a number to look for |
| n/a | fails | | It never fails (2.18) |
| [recipes-read-a-header](recipes-read-a-header.kav) | recipes | positive | one header of an HTTP message |
| [recipes-value-of-a-query-parameter](recipes-value-of-a-query-parameter.kav) | recipes | positive | a query parameter's value |
| [recipes-split-at-the-first-colon](recipes-split-at-the-first-colon.kav) | recipes | positive | headers split at their first colon |
| n/a | stages | | The spec gives no check while compiling for it: a call on literals runs as one on values worked out (2.18) |
