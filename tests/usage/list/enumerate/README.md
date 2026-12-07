# list.enumerate

`xs.enumerate() -> [(Int, T)]` gives each item with its position, from 0, as a list of pairs. It is used as a value, and in a `for` that takes each pair apart ([2.2](../../../../docs/spec/02-types/02-collections.md), [4.4](../../../../docs/spec/04-control-flow.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-numbered-list](basic-numbered-list.kav) | basic | positive | numbered steps in a for loop |
| n/a | forms | | it has one form: the method call |
| n/a | layout | | made by the tool from the other cases |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 5 rows | literal, variable, map result, slice, range |
| n/a | types | | the item types it takes are in edges and in the group's shapes matrix |
| [nest-index-of-pair](nest-index-of-pair.kav) | nest | positive | `enumerate()[1].0` |
| [chain-filter-by-position](chain-filter-by-position.kav) | chain | positive | keep items at even positions |
| n/a | places | | a method call is an expression: nest and recipes show it in lambdas, loops and functions |
| n/a | mix | | the recipes use it with other features |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | one, Unicode, nested, optionals |
| [misuse-start-argument](misuse-start-argument.kav) | misuse | negative | `enumerate(1)` is refused |
| n/a | fails | | it never fails while running |
| [recipes-numbered-receipt](recipes-numbered-receipt.kav) | recipes | positive | a numbered receipt |
| n/a | stages | | enumerate never fails, and gives the same pairs at every stage |
| [conformance: enumerate-gives-index-and-item](../../../conformance/02-types/enumerate-gives-index-and-item.kav) | basic | positive | enumerate as a value |
| [conformance: list-reading-methods-on-empty-and-full-lists](../../../conformance/02-types/list-reading-methods-on-empty-and-full-lists.kav) | edges | positive | enumerate of an empty list |
