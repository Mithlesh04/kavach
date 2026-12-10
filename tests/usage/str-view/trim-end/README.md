# str-view.trim_end

`v.trim_end() -> StrView`: the view without the spaces at its end, as a view. Spec [2.18](../../../../docs/spec/02-types/18-text-views.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic.cases.toml](../basic.cases.toml) | basic | positive, row `trim-end` | the end only |
| n/a | forms | | One way to write it: a method call |
| n/a | layout | | Made by the tool from the other cases; no line break changes what it means |
| [inputs.cases.toml](../inputs.cases.toml) | inputs | positive, row `trim-end-of-a-slice` | a slice of a view |
| n/a | types | | It takes and gives fixed types (2.18), with no generics |
| [nest.cases.toml](../nest.cases.toml) | nest | positive, row `trim-end` | its length inside a subtraction |
| [chain.cases.toml](../chain.cases.toml) | chain | positive, row `trim-end` | then `ends_with` |
| n/a | places | | A method call is an expression and goes wherever its view does; the places cases show a view in a task, a lambda and a list |
| n/a | mix | | Nothing it does depends on another feature; the recipes combine it with others |
| [edges.cases.toml](../edges.cases.toml) | edges | positive, 2 rows `trim-end-…` | the start kept, only spaces |
| [misuse.cases.toml](../misuse.cases.toml) | misuse | negative, row `trim-end` | a count given |
| n/a | fails | | It never fails (2.18) |
| [recipes-trailing-spaces](recipes-trailing-spaces.kav) | recipes | positive | lines shown without their trailing spaces |
| [recipes-hard-line-breaks](recipes-hard-line-breaks.kav) | recipes | positive | hard line breaks found from trailing spaces |
| [recipes-numbers-in-a-padded-column](recipes-numbers-in-a-padded-column.kav) | recipes | positive | numbers read from a right-padded column |
| n/a | stages | | The spec gives no check while compiling for it: a call on literals runs as one on values worked out (2.18) |
