# list.last

`xs.last() -> T?` gives the last item, or `none` for an empty list ([2.2](../../../../docs/spec/02-types/02-collections.md)). `xs[#1]` reads it too, and panics on an empty list ([2.19](../../../../docs/spec/02-types/19-indexing-and-slicing.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-latest](basic-latest.kav) | basic | positive | the latest reading |
| n/a | forms | | it has one form: the method call |
| n/a | layout | | made by the tool from the other cases |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 6 rows | literal, variable, sort, slice, joined, range |
| n/a | types | | the item types it takes are in edges and in the group's shapes matrix |
| [nest-in-compare](nest-in-compare.kav) | nest | positive | inside a comparison with first |
| [chain-after-map](chain-after-map.kav) | chain | positive | `map(…).last()?.len()` |
| n/a | places | | a method call is an expression: nest and recipes show it in lambdas, loops and functions |
| n/a | mix | | the recipes use it with other features |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | empty, one, Unicode, nested, smallest Int8 |
| [misuse-count-argument](misuse-count-argument.kav) | misuse | negative | `last(2)` is refused; a slice does it |
| n/a | fails | | it never fails while running |
| [recipes-latest-reading](recipes-latest-reading.kav) | recipes | positive | the latest reading and the change |
| n/a | stages | | last never fails: an empty list gives none, known or not |
| [conformance: list-first-last-and-get-of-nothing-are-none](../../../conformance/02-types/list-first-last-and-get-of-nothing-are-none.kav) | edges | positive | last of an empty list |
