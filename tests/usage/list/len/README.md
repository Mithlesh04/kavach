# list.len

`xs.len() -> Int` gives how many items the list holds. A range has it too, as the list of its numbers would ([2.2](../../../../docs/spec/02-types/02-collections.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-count-items](basic-count-items.kav) | basic | positive | len of three scores is 3 |
| n/a | forms | | it has one form: the method call |
| n/a | layout | | made by the tool from the other cases |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 6 rows | literal, variable, joined lists, filter result, slice, range |
| n/a | types | | the item types it takes are in edges and in the group's shapes matrix |
| [nest-last-index](nest-last-index.kav) | nest | positive | `names[names.len() - 1]` |
| [chain-is-odd](chain-is-odd.kav) | chain | positive | filter, then len, then is_odd |
| n/a | places | | a method call is an expression: nest and recipes show it in lambdas, loops and functions |
| [mix-with-features.cases.toml](mix-with-features.cases.toml) | mix | positive, 10 rows | a match with a guard, while with pop, `?.` on an optional field, require and ensure, an error function with `try`, a Number bound, tasks in a list, a default argument, dict values in `if`, a test block |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 7 rows | empty, one, empty text, Unicode, nested, optionals, limited |
| [misuse-len-function](misuse-len-function.kav) | misuse | negative | `len(xs)` is refused |
| n/a | fails | | it never fails while running |
| [recipes-count-pages](recipes-count-pages.kav) | recipes | positive | the number of pages of results |
| [recipes-split-a-bill](recipes-split-a-bill.kav) | recipes | positive | a bill split evenly, with what is left over |
| [recipes-checklist-progress](recipes-checklist-progress.kav) | recipes | positive | how much of a checklist is done, as a percent and a bar |
| n/a | stages | | len never fails, and gives the same count whether the list is known while compiling or not |
| [conformance: list-reading-methods-on-empty-and-full-lists](../../../conformance/02-types/list-reading-methods-on-empty-and-full-lists.kav) | edges | positive | reading methods on an empty list |
