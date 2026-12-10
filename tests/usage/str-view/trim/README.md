# str-view.trim

`v.trim() -> StrView`: the view without the spaces at both ends, as a view, with nothing copied. Spec [2.18](../../../../docs/spec/02-types/18-text-views.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic.cases.toml](../basic.cases.toml) | basic | positive, row `trim` | both ends |
| n/a | forms | | One way to write it: a method call |
| n/a | layout | | Made by the tool from the other cases; no line break changes what it means |
| [inputs.cases.toml](../inputs.cases.toml) | inputs | positive, row `trim-of-a-slice` | a slice of a view |
| n/a | types | | It takes and gives fixed types (2.18), with no generics |
| [nest.cases.toml](../nest.cases.toml) | nest | positive, row `trim` | read as a number inside arithmetic |
| [chain.cases.toml](../chain.cases.toml) | chain | positive, row `trim` | then split |
| [places-in-a-lambda](places-in-a-lambda.kav) | places | positive | inside a lambda given to `map` |
| n/a | mix | | Nothing it does depends on another feature; the recipes combine it with others |
| [edges.cases.toml](../edges.cases.toml) | edges | positive, 3 rows `trim-…` | nothing to trim, only spaces, inner spaces kept |
| [misuse.cases.toml](../misuse.cases.toml) | misuse | negative, row `trim` | characters to trim given |
| n/a | fails | | It never fails (2.18) |
| [recipes-sum-a-csv-row](../split/recipes-sum-a-csv-row.kav) | recipes | positive | each CSV cell trimmed before it is read as a number |
| [recipes-read-a-key-value-config](recipes-read-a-key-value-config.kav) | recipes | positive | a key = value config read into a dict |
| [recipes-answers-typed-with-spaces](recipes-answers-typed-with-spaces.kav) | recipes | positive | typed answers trimmed and compared |
| n/a | stages | | The spec gives no check while compiling for it: a call on literals runs as one on values worked out (2.18) |
