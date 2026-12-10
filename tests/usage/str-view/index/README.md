# str-view.index

`v[i]`: the view's character `i`, a `Char`, and `v[#k]` the `k`th from the end, as for a `String` ([2.19](../../../../docs/spec/02-types/19-indexing-and-slicing.md)). Out of range panics. Spec [2.18](../../../../docs/spec/02-types/18-text-views.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic.cases.toml](../basic.cases.toml) | basic | positive, row `index` | one character |
| n/a | forms | | `v[i]` and `v[#k]`, both in the inputs table |
| n/a | layout | | Made by the tool from the other cases; no line break changes what it means |
| [inputs.cases.toml](../inputs.cases.toml) | inputs | positive, 2 rows `index-…` | an index worked out, and `#2` |
| n/a | types | | It takes and gives fixed types (2.18), with no generics |
| [nest.cases.toml](../nest.cases.toml) | nest | positive, row `index` | two characters in a list |
| [chain.cases.toml](../chain.cases.toml) | chain | positive, row `index` | the `Char` goes on to `is_upper` |
| n/a | places | | A method call is an expression and goes wherever its view does; the places cases show a view in a task, a lambda and a list |
| [recipes-kind-of-line](recipes-kind-of-line.kav) | mix | positive | the first character as a `match` subject |
| [edges.cases.toml](../edges.cases.toml) | edges | positive, 3 rows `index-…` | one character, `#1`, Devanagari |
| [misuse.cases.toml](../misuse.cases.toml) | misuse | negative, row `index` | a float index |
| [fails.cases.toml](../fails.cases.toml) | fails | failure, 2 rows `index-…` | past the end, and negative, worked out while running |
| [recipes-kind-of-line](recipes-kind-of-line.kav) | recipes | positive | the kind of each config line, by its first character |
| [recipes-check-digit-of-an-id](recipes-check-digit-of-an-id.kav) | recipes | positive | a check digit read from the end |
| [recipes-initials-of-names](recipes-initials-of-names.kav) | recipes | positive | initials from each word's first character |
| [stages.cases.toml](../stages.cases.toml) | stages | negative, row `index-written-negative` | a negative index written is refused; worked out it panics (fails) |
