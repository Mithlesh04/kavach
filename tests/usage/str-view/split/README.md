# str-view.split

`v.split(sep) -> [StrView]`: the view's parts between each `sep`, as views of the same string. Spec [2.18](../../../../docs/spec/02-types/18-text-views.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic.cases.toml](../basic.cases.toml) | basic | positive, row `split` | three parts copied out |
| n/a | forms | | One way to write it: a method call |
| n/a | layout | | Made by the tool from the other cases; no line break changes what it means |
| [inputs.cases.toml](../inputs.cases.toml) | inputs | positive, row `split-separator-from-a-slice` | a separator made by a slice |
| n/a | types | | It takes and gives fixed types (2.18), with no generics |
| [nest.cases.toml](../nest.cases.toml) | nest | positive, row `split` | one part read by index |
| [chain.cases.toml](../chain.cases.toml) | chain | positive, row `split` | each part trimmed and copied out |
| [places-given-to-a-task](places-given-to-a-task.kav) | places | positive | in a function a spawned task runs |
| n/a | mix | | Nothing it does depends on another feature; the recipes combine it with others |
| [edges.cases.toml](../edges.cases.toml) | edges | positive, 4 rows `split-…` | no separator, separators at the ends, a long one, Devanagari |
| [misuse.cases.toml](../misuse.cases.toml) | misuse | negative, row `split` | no separator |
| n/a | fails | | It never fails (2.18) |
| [recipes-sum-a-csv-row](recipes-sum-a-csv-row.kav) | recipes | positive | the numbers of a CSV row added up |
| [recipes-read-key-value-fields](recipes-read-key-value-fields.kav) | recipes | positive | the key=value fields of a line, split twice with no copy |
| [recipes-numbers-from-a-route](recipes-numbers-from-a-route.kav) | recipes | positive | name and number pairs read from a path |
| n/a | stages | | The spec gives no check while compiling for it: a call on literals runs as one on values worked out (2.18) |
