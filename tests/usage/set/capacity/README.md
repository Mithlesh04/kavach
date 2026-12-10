# set.capacity

`Set.capacity(n: Int) -> Set<T>` and `Set.capacity(n: Int, first: [T]) -> Set<T>` make a set of at most `n` values, maybe with the values of the list `first`, for an `n` worked out while the program runs. The limit belongs to the value. A number known while compiling is a compile error that names `Set<max: n>`; below 0 counts as 0; more first values than `n` is a panic ([2.2](../../../../docs/spec/02-types/02-collections.md), [14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-room-for-n](basic-room-for-n.kav) | basic | positive | a set of two names |
| n/a | forms | | it has one form: the method call |
| n/a | layout | | made by the tool from the other cases |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 7 rows | parameter, expressions, first values, a range, below 0 |
| [types.matrix.toml](types.matrix.toml) | types | positive, pairwise | every item type of values.toml, sized ones too, at a capacity below 0, of 0, 1, just full and with room left |
| [nest-in-dict](nest-in-dict.kav) | nest | positive | two sets with their own limits in a dict |
| [chain-to-list](chain-to-list.kav) | chain | positive | capacity with first values, then to_list |
| n/a | places | | a method call is an expression: nest and recipes show it in lambdas, loops and functions |
| [mix-seat-with-a-default-and-break.cases.toml](mix-seat-with-a-default-and-break.cases.toml) | mix | positive, 6 rows | a default size, named arguments, a loop that breaks when full |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | empty first values, -0.0, Unicode, equal lists, Int8 limits |
| [misuse-first-not-a-list](misuse-first-not-a-list.kav) | misuse | negative | a set as the first values |
| [fails-too-many-first](fails-too-many-first.kav) | fails | failure | three first values for two |
| [recipes-raffle-winners](recipes-raffle-winners.kav) | recipes | positive | different raffle winners |
| [recipes-seats-in-a-room](recipes-seats-in-a-room.kav) | recipes | positive | seats booked until the room is full |
| [recipes-first-error-codes](recipes-first-error-codes.kav) | recipes | positive | the first few different error codes of a log |
| [stages-known-number](stages-known-number.kav) | stages | negative | a size known while compiling names `Set<max: 3>` |
| [stages-worked-out-number](stages-worked-out-number.kav) | stages | positive | the same size worked out while running |
| [conformance: capacity-holds-at-most-n](../../../conformance/02-types/capacity-holds-at-most-n.kav) | basic | positive | `Set.capacity(n, [7, 7])` |
| [conformance: capacity-full-set-panics](../../../conformance/02-types/capacity-full-set-panics.kav) | fails | failure | a new value in a full set |
