# str-view.slice

`v[start:end:step]`: a slice of the view, clamped as any slice is, as a view: of the same string, or, with a step other than 1, of a new string holding those characters ([2.19](../../../../docs/spec/02-types/19-indexing-and-slicing.md)). `v.view(a, b)` is gone. Spec [2.18](../../../../docs/spec/02-types/18-text-views.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic.cases.toml](../basic.cases.toml) | basic | positive, row `slice` | characters 7 to 11 |
| n/a | forms | | One way to write it: brackets; the gone `view(a, b)` is in misuse |
| n/a | layout | | Made by the tool from the other cases; no line break changes what it means |
| [inputs.cases.toml](../inputs.cases.toml) | inputs | positive, row `slice-from-find` | a start from `find`, the end left out |
| n/a | types | | It takes and gives fixed types (2.18), with no generics |
| [nest.cases.toml](../nest.cases.toml) | nest | positive, row `slice` | compared with a `String` |
| [chain.cases.toml](../chain.cases.toml) | chain | positive, row `slice` | trimmed, then measured |
| n/a | places | | A method call is an expression and goes wherever its view does; the places cases show a view in a task, a lambda and a list |
| n/a | mix | | Nothing it does depends on another feature; the recipes combine it with others |
| [edges.cases.toml](../edges.cases.toml) | edges | positive, 4 rows `slice-…` | empty range, a step, reversed, a slice of a slice |
| [misuse.cases.toml](../misuse.cases.toml) | misuse | negative, row `slice` | `v.view(2, 8)` |
| [fails.cases.toml](../fails.cases.toml) | fails | failure, row `slice-step-zero` | a step worked out to 0 |
| [recipes-error-lines-of-a-log](../lines/recipes-error-lines-of-a-log.kav) | recipes | positive | the message after a log line's time and level |
| [recipes-fixed-width-columns](recipes-fixed-width-columns.kav) | recipes | positive | fields cut from fixed-width columns |
| [recipes-palindromes-in-a-sentence](recipes-palindromes-in-a-sentence.kav) | recipes | positive | palindromes found with a reversed slice |
| [stages.cases.toml](../stages.cases.toml) | stages | negative, row `slice-written-step-zero` | a step of 0 written is refused; worked out it panics (fails) |
