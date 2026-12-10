# list.inner_join

`items.inner_join(other: [U], key: fn(T) -> K, other_key: fn(U) -> K, row: fn(T, U) -> S) -> [S]` gives `row(a, b)` for each item `a` and item `b` of `other` with equal keys: in the order of `items`, and an item's matches in the order of `other`. The keys are of one type ([14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md#grouping-and-statistics)).

Rows are tuples here.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-orders-with-names](basic-orders-with-names.kav) | basic | positive | orders with their buyers' names |
| n/a | forms | | it has one form: the method call |
| n/a | layout | | made by the tool from the other cases |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 5 rows | `.field` and lambda keys, worked-out keys, a slice, `+` |
| n/a | types | | the item types it takes are in edges and in the group's shapes matrix |
| [nest-per-day](nest-per-day.kav) | nest | positive | inner_join inside map |
| [chain-total-per-name](chain-total-per-name.kav) | chain | positive | join, then a sum per key |
| n/a | places | | a method call is an expression: nest and recipes show it in lambdas, loops and functions |
| [mix-with-features.cases.toml](mix-with-features.cases.toml) | mix | positive, 9 rows | a chain over records, a union field matched with a guard, an optional field in the row, an error function with `try`, a generic key, a task, a dict as pairs, an example, a method |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 7 rows | empty, no match, two matches, repeats, order, Unicode |
| [misuse-no-row](misuse-no-row.kav) | misuse | negative | the row lambda left out |
| n/a | fails | | inner_join fails only where its lambdas do |
| [recipes-price-invoice-lines](recipes-price-invoice-lines.kav) | recipes | positive | invoice lines priced from products |
| [recipes-price-the-order-lines](recipes-price-the-order-lines.kav) | recipes | positive | order lines joined to products for a bill |
| [recipes-students-per-teacher](recipes-students-per-teacher.kav) | recipes | positive | students joined to their class teacher, then listed per teacher |
| n/a | stages | | the spec checks none of its values while compiling (1.8 covers operators, indexes and `unwrap`, not this method), so a literal list and one worked out while running give the same result in every stage |
| [conformance: inner-join-gives-every-matching-pair](../../../conformance/14-standard-library/inner-join-gives-every-matching-pair.kav) | basic | positive | every matching pair, in order |
| [conformance: join-keys-are-of-one-type](../../../conformance/14-standard-library/join-keys-are-of-one-type.kav) | misuse | negative | keys of two types |
| [conformance: merge-names-inner-join](../../../conformance/14-standard-library/merge-names-inner-join.kav) | misuse | negative | `merge` |
| [conformance: join-given-lambdas-names-inner-join](../../../conformance/14-standard-library/join-given-lambdas-names-inner-join.kav) | misuse | negative | `join` given lambdas |
