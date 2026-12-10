# ring.capacity

`Ring.capacity(n: Int) -> Ring<T>` and `Ring.capacity(n: Int, first: [T]) -> Ring<T>` make a ring of size `n`, for an `n` worked out while the program runs. Given more first items than `n`, it keeps the last `n`, so it never fails for that. A number below 0 counts as 0; one above 4,294,967,294 is a panic; a number known while compiling is a compile error that names `Ring<T, max: n>` ([2.2](../../../../docs/spec/02-types/02-collections.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-size-from-a-setting](basic-size-from-a-setting.kav) | basic | positive | a window of 2 made in a function |
| n/a | forms | | it has one form: the method call |
| n/a | layout | | made by the tool from the other cases |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 5 rows | parameter, arithmetic, a method's result, zero, below zero |
| [types.matrix.toml](types.matrix.toml) | types | positive, pairwise | every item type of values.toml, sized ones too, at a capacity below 0, of 0, 1, just full and with room left |
| [nest-in-a-record](nest-in-a-record.kav) | nest | positive | a record's `Ring<String>` field |
| [chain-then-to-list](chain-then-to-list.kav) | chain | positive | `.to_list()[::-1]` |
| n/a | places | | a method call is an expression: nest and recipes show it in lambdas, loops and functions |
| n/a | mix | | the recipes use it with other features |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 6 rows | 1, exactly n, 1000, below 0, 0, Unicode |
| [misuse-items-of-another-type](misuse-items-of-another-type.kav) | misuse | negative | text as the first items of a `Ring<Int>` |
| [recipes-moving-average](recipes-moving-average.kav) | recipes | positive | a moving average |
| [recipes-undo-history-of-a-set-depth](recipes-undo-history-of-a-set-depth.kav) | recipes | positive | undo steps kept to a depth from settings |
| [recipes-recent-logins-with-first-entries](recipes-recent-logins-with-first-entries.kav) | recipes | positive | first entries past the size, then a push |
| [stages-size-set-in-a-loop](stages-size-set-in-a-loop.kav) | stages | positive | a size a loop sets is worked out while running |
| [conformance: capacity-with-a-known-number-is-an-error](../../../conformance/02-types/capacity-with-a-known-number-is-an-error.kav) | stages | negative | a written number names the type to write, for lists |
| [conformance: ring-keeps-the-last-n](../../../conformance/02-types/ring-keeps-the-last-n.kav) | basic | positive | sizes 0, 2 and 3, first items |
| [conformance: a-ring-past-the-limit-panics](../../../conformance/02-types/a-ring-past-the-limit-panics.kav) | fails | failure | a size above 4,294,967,294 |
