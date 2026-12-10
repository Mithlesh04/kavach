# str-view.to_string

`v.to_string() -> String`: the view's text, copied: a string of its own, which lets the big string go. Spec [2.18](../../../../docs/spec/02-types/18-text-views.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic.cases.toml](../basic.cases.toml) | basic | positive, row `to-string` | copied out and joined |
| n/a | forms | | One way to write it: a method call |
| n/a | layout | | Made by the tool from the other cases; no line break changes what it means |
| [inputs.cases.toml](../inputs.cases.toml) | inputs | positive, row `to-string-of-a-slice` | a slice of a view |
| n/a | types | | It takes and gives fixed types (2.18), with no generics |
| [nest.cases.toml](../nest.cases.toml) | nest | positive, row `to-string` | two copies in a list |
| [chain.cases.toml](../chain.cases.toml) | chain | positive, row `to-string` | then `upper` |
| [places-kept-in-a-list](places-kept-in-a-list.kav) | places | positive | views kept in a list |
| n/a | mix | | Nothing it does depends on another feature; the recipes combine it with others |
| [edges.cases.toml](../edges.cases.toml) | edges | positive, 2 rows `to-string-…` | an empty view, a view made with a step |
| [misuse.cases.toml](../misuse.cases.toml) | misuse | negative, row `to-string` | `upper` on a view |
| n/a | fails | | It never fails (2.18) |
| [recipes-settings-without-comments](../starts-with/recipes-settings-without-comments.kav) | recipes | positive | the kept lines copied out |
| [recipes-unique-tags](recipes-unique-tags.kav) | recipes | positive | tags copied out, made unique and sorted |
| [recipes-title-of-a-long-document](recipes-title-of-a-long-document.kav) | recipes | positive | a document's first line kept as its title |
| n/a | stages | | The spec gives no check while compiling for it: a call on literals runs as one on values worked out (2.18) |
