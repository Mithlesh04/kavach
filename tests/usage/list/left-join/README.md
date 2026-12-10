# list.left_join

`items.left_join(other: [U], key: fn(T) -> K, other_key: fn(U) -> K, row: fn(T, U?) -> S) -> [S]` gives what `inner_join` gives, and `row(a, none)` for each item `a` that matches nothing, in the order of `items`. A right join is a left join written the other way round ([14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md#grouping-and-statistics)).

Rows are tuples here.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-unknown-buyer](basic-unknown-buyer.kav) | basic | positive | an order with no matching user |
| n/a | forms | | it has one form: the method call |
| n/a | layout | | made by the tool from the other cases |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 4 rows | a variable, two slices, `+` |
| n/a | types | | the item types it takes are in edges and in the group's shapes matrix |
| [nest-per-day](nest-per-day.kav) | nest | positive | left_join inside map |
| [chain-missing-users](chain-missing-users.kav) | chain | positive | left_join, filter, map, unique |
| n/a | places | | a method call is an expression: nest and recipes show it in lambdas, loops and functions |
| [mix-with-features.cases.toml](mix-with-features.cases.toml) | mix | positive, 8 rows | a chain over records, an optional union matched with a guard, pairs with `if let`, an error function with `try`, a generic key, a task, a dict as pairs, an example |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | empty, no match, two matches, mixed |
| [misuse-no-row](misuse-no-row.kav) | misuse | negative | the row lambda left out |
| n/a | fails | | left_join fails only where its lambdas do |
| [recipes-orders-with-shipping](recipes-orders-with-shipping.kav) | recipes | positive | every order with its shipping status |
| [recipes-employees-and-desks](recipes-employees-and-desks.kav) | recipes | positive | every employee with their desk, or none yet |
| [recipes-sales-short-of-target](recipes-sales-short-of-target.kav) | recipes | positive | reps who sold less than their target |
| n/a | stages | | the spec checks none of its values while compiling (1.8 covers operators, indexes and `unwrap`, not this method), so a literal list and one worked out while running give the same result in every stage |
| [conformance: left-join-keeps-items-that-match-nothing](../../../conformance/14-standard-library/left-join-keeps-items-that-match-nothing.kav) | basic | positive | `row(a, none)` for an item that matches nothing |
| [conformance: join-keys-are-of-one-type](../../../conformance/14-standard-library/join-keys-are-of-one-type.kav) | misuse | negative | keys of two types |
