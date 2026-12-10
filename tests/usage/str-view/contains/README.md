# str-view.contains

`v.contains(text) -> Bool`: whether `text` is in the view. Spec [2.18](../../../../docs/spec/02-types/18-text-views.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic.cases.toml](../basic.cases.toml) | basic | positive, row `contains` | text in the middle |
| n/a | forms | | One way to write it: a method call |
| n/a | layout | | Made by the tool from the other cases; no line break changes what it means |
| [inputs.cases.toml](../inputs.cases.toml) | inputs | positive, row `contains-an-expression` | a `String` worked out by an expression |
| n/a | types | | It takes and gives fixed types (2.18), with no generics |
| [nest.cases.toml](../nest.cases.toml) | nest | positive, row `contains` | the test of a filter |
| n/a | chain | | It gives a `Bool`, which has no methods to chain; the nest case uses it in a condition |
| n/a | places | | A method call is an expression and goes wherever its view does; the places cases show a view in a task, a lambda and a list |
| n/a | mix | | Nothing it does depends on another feature; the recipes combine it with others |
| [edges.cases.toml](../edges.cases.toml) | edges | positive, 2 rows `contains-…` | past the end of a slice, Devanagari |
| [misuse.cases.toml](../misuse.cases.toml) | misuse | negative, row `contains` | a list of texts |
| n/a | fails | | It never fails (2.18) |
| [recipes-error-lines-of-a-log](../lines/recipes-error-lines-of-a-log.kav) | recipes | positive | ERROR lines found in a log |
| [recipes-lines-that-mention-a-word](recipes-lines-that-mention-a-word.kav) | recipes | positive | line numbers that mention a word |
| [recipes-products-with-a-tag](recipes-products-with-a-tag.kav) | recipes | positive | products picked by a tag |
| n/a | stages | | The spec gives no check while compiling for it: a call on literals runs as one on values worked out (2.18) |
