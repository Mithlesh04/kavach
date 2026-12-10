# list.capacity

`List.capacity(n: Int) -> [T]` and `List.capacity(n: Int, first: [T]) -> [T]` make a list of at most `n` items, for an `n` worked out while the program runs. The type is the plain `[T]`; the limit belongs to the value and goes with its copies. A number known while compiling is a compile error that names `List<max: n>`; below 0 counts as 0; above 4,294,967,294, or more first items than `n`, is a panic ([2.2](../../../../docs/spec/02-types/02-collections.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-room-for-n](basic-room-for-n.kav) | basic | positive | a queue of two |
| n/a | forms | | it has one form: the method call |
| n/a | layout | | made by the tool from the other cases |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 6 rows | parameter, expressions, first entries, a range's list |
| [types.matrix.toml](types.matrix.toml) | types | positive, pairwise | every item type of values.toml, sized ones too, at a capacity below 0, of 0, 1, just full and with room left |
| [nest-in-dict](nest-in-dict.kav) | nest | positive | stored as a dict value, keeps its limit |
| [chain-then-sort](chain-then-sort.kav) | chain | positive | capacity, then sort |
| n/a | places | | a method call is an expression: nest and recipes show it in lambdas, loops and functions |
| [mix-with-features.cases.toml](mix-with-features.cases.toml) | mix | positive, 11 rows | a loop with `break`, a record field, an error function with `continue`, a generic function, dict values with `?.` and `??`, a task, contracts and an example, a default argument, a test block, frozen, a match arm |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | zero, Unicode, nested, room left, optionals |
| [misuse-first-not-a-list](misuse-first-not-a-list.kav) | misuse | negative | a number as the first items |
| [recipes-take-a-batch](recipes-take-a-batch.kav) | recipes | positive | a batch of orders sized while running |
| [recipes-first-page-of-search-results](recipes-first-page-of-search-results.kav) | recipes | positive | a page of results as big as the page size |
| [recipes-keep-the-first-errors](recipes-keep-the-first-errors.kav) | recipes | positive | errors kept up to a limit, the rest counted |
| [stages-known-number](stages-known-number.kav) | stages | negative | a size known while compiling is refused |
| [stages-worked-out-number](stages-worked-out-number.kav) | stages | positive | the same size worked out while running |
| [conformance: capacity-holds-at-most-n](../../../conformance/02-types/capacity-holds-at-most-n.kav) | basic | positive | capacity of lists, dicts and sets |
| [conformance: capacity-with-a-known-number-is-an-error](../../../conformance/02-types/capacity-with-a-known-number-is-an-error.kav) | misuse | negative | a known number names `List<max: n>` |
| [conformance: capacity-below-zero-holds-nothing](../../../conformance/02-types/capacity-below-zero-holds-nothing.kav) | edges | positive | below 0 counts as 0 |
| [conformance: capacity-above-the-limit-panics](../../../conformance/02-types/capacity-above-the-limit-panics.kav) | fails | failure | above 4,294,967,294 |
| [conformance: capacity-too-many-first-entries-panics](../../../conformance/02-types/capacity-too-many-first-entries-panics.kav) | fails | failure | more first items than n |
| [conformance: capacity-full-list-panics](../../../conformance/02-types/capacity-full-list-panics.kav) | fails | failure | a push onto a full list |
| [conformance: capacity-copy-keeps-limit-panics](../../../conformance/02-types/capacity-copy-keeps-limit-panics.kav) | fails | failure | a copy keeps the limit |
