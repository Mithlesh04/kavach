# list.sort_by

`items.sort_by(key: fn(T) -> K) -> [T]` gives a copy sorted by `key(item)`, where `K` has an order ([1.8](../../../../docs/spec/01-basics/08-operators.md#18-operators)). Items with equal keys keep their order. A tuple key sorts by several keys ([14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-by-age](basic-by-age.kav) | basic | positive | people by age |
| n/a | forms | | it has one form: the method call |
| n/a | layout | | made by the tool from the other cases |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 6 rows | `.field` lambda, named function, negated, tuple keys, a method call |
| [../sort/types.matrix.toml](../sort/types.matrix.toml) | types | positive, matrix | every built-in value type has an order: sort, sort_by, min, max, min_by and max_by agree on empty, one and many items |
| [nest-by-smallest](nest-by-smallest.kav) | nest | positive | `min` inside the key |
| [chain-shortest-first](chain-shortest-first.kav) | chain | positive | sort_by, map, join |
| n/a | places | | a method call is an expression: nest and recipes show it in lambdas, loops and functions |
| [mix-with-features.cases.toml](mix-with-features.cases.toml) | mix | positive, 10 rows | dict pairs in `for`, a key from `??`, a key a `match` works out, a `Comparable` bound, an error function with `try`, a task, a method with a default, a `for` with `break`, an example, a test block |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 6 rows | empty, one, all keys equal, Bool, Char and text keys |
| [misuse-descending-argument](misuse-descending-argument.kav) | misuse | negative | `descending: true` |
| n/a | fails | | sort_by fails only where its key does |
| [recipes-largest-files-first](recipes-largest-files-first.kav) | recipes | positive | files, largest first |
| [recipes-leaderboard-ties-by-name](recipes-leaderboard-ties-by-name.kav) | recipes | positive | points high to low, ties by name |
| [recipes-tasks-by-priority-then-due](recipes-tasks-by-priority-then-due.kav) | recipes | positive | tasks by priority, then by due day |
| n/a | stages | | it has no `require` on a number and never fails itself, so values known while compiling give nothing different from values worked out while running (1.8, 7.7) |
| [conformance: sort-by-keeps-equal-keys-in-order](../../../conformance/14-standard-library/sort-by-keeps-equal-keys-in-order.kav) | edges | positive | stable in a long list |
| [conformance: list-sort-by-puts-nan-keys-last](../../../conformance/14-standard-library/list-sort-by-puts-nan-keys-last.kav) | edges | positive | `NaN` keys last |
| [conformance: sort-by-needs-an-ordered-key](../../../conformance/14-standard-library/sort-by-needs-an-ordered-key.kav) | misuse | negative | a record key |
| [conformance: sort-and-slices-give-copies](../../../conformance/14-standard-library/sort-and-slices-give-copies.kav) | edges | positive | the list doesn't change |
