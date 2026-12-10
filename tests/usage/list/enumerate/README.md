# list.enumerate

`xs.enumerate() -> [(Int, T)]` gives each item with its position, from 0, as a list of pairs. It is used as a value, and in a `for` that takes each pair apart ([2.2](../../../../docs/spec/02-types/02-collections.md), [4.4](../../../../docs/spec/04-control-flow.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-numbered-list](basic-numbered-list.kav) | basic | positive | numbered steps in a for loop |
| n/a | forms | | it has one form: the method call |
| n/a | layout | | made by the tool from the other cases |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 5 rows | literal, variable, map result, slice, range |
| [types.matrix.toml](types.matrix.toml) | types | positive, matrix | every built-in value type, empty, one and many items |
| [nest-index-of-pair](nest-index-of-pair.kav) | nest | positive | `enumerate()[1].0` |
| [chain-filter-by-position](chain-filter-by-position.kav) | chain | positive | keep items at even positions |
| n/a | places | | a method call is an expression: nest and recipes show it in lambdas, loops and functions |
| [mix-with-features.cases.toml](mix-with-features.cases.toml) | mix | positive, 10 rows | a match with `continue`, after `sort_by` on records, an optional tuple with `if let`, line numbers in an error, a generic function, a dict built in a loop, tasks, an example, nested lists with a test block, a frozen list with `break` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | one, Unicode, nested, optionals |
| [misuse-start-argument](misuse-start-argument.kav) | misuse | negative | `enumerate(1)` is refused |
| n/a | fails | | it never fails while running |
| [recipes-numbered-receipt](recipes-numbered-receipt.kav) | recipes | positive | a numbered receipt |
| [recipes-leaderboard-with-medals](recipes-leaderboard-with-medals.kav) | recipes | positive | ranks with medals for the first two |
| [recipes-find-todo-lines](recipes-find-todo-lines.kav) | recipes | positive | the line numbers of TODO notes |
| n/a | stages | | enumerate never fails, and gives the same pairs at every stage |
| [conformance: enumerate-gives-index-and-item](../../../conformance/02-types/enumerate-gives-index-and-item.kav) | basic | positive | enumerate as a value |
| [conformance: list-reading-methods-on-empty-and-full-lists](../../../conformance/02-types/list-reading-methods-on-empty-and-full-lists.kav) | edges | positive | enumerate of an empty list |
