# str-view.is_empty

`v.is_empty() -> Bool`: whether the view holds no characters. Spec [2.18](../../../../docs/spec/02-types/18-text-views.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic.cases.toml](../basic.cases.toml) | basic | positive, row `is-empty` | a view of empty text |
| n/a | forms | | One way to write it: a method call |
| n/a | layout | | Made by the tool from the other cases; no line break changes what it means |
| [inputs.cases.toml](../inputs.cases.toml) | inputs | positive, row `is-empty-of-an-empty-slice` | an empty slice of a view |
| n/a | types | | It takes and gives fixed types (2.18), with no generics |
| [nest.cases.toml](../nest.cases.toml) | nest | positive, row `is-empty` | inside a list literal |
| n/a | chain | | It gives a `Bool`, which has no methods to chain |
| n/a | places | | A method call is an expression and goes wherever its view does; the places cases show a view in a task, a lambda and a list |
| [recipes-kind-of-line](../index/recipes-kind-of-line.kav) | mix | positive | with `return` before a `match` |
| [edges.cases.toml](../edges.cases.toml) | edges | positive, 2 rows `is-empty-…` | spaces, and spaces trimmed |
| [misuse.cases.toml](../misuse.cases.toml) | misuse | negative, row `is-empty` | a view used as a `Bool` |
| n/a | fails | | It never fails (2.18) |
| [recipes-settings-without-comments](../starts-with/recipes-settings-without-comments.kav) | recipes | positive | blank lines left out |
| [recipes-paragraphs-between-blank-lines](recipes-paragraphs-between-blank-lines.kav) | recipes | positive | paragraphs found between blank lines |
| [recipes-fields-left-blank-in-a-form](recipes-fields-left-blank-in-a-form.kav) | recipes | positive | required fields left blank |
| n/a | stages | | The spec gives no check while compiling for it: a call on literals runs as one on values worked out (2.18) |
