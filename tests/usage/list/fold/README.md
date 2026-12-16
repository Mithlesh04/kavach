# list.fold

`items.fold(start, f)` makes one value from all the items: `f(so_far, item)` for each item in order, where `so_far` is `start` at first and then what `f` gave last. An empty list gives `start`, and an `f` that can fail ends it at its first error. A range has it too ([14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md)). Sets and streams: [set/fold](../../set/fold/README.md), [stream/fold](../../stream/fold/README.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-product](basic-a-product.kav) | basic | positive | fold multiplies a list's numbers into one, starting from 1. |
| [forms.cases.toml](forms.cases.toml) | forms | positive, 5 rows | a lambda with a block, written types, a named function, a lambda in a constant, `_` |
| n/a | layout | | made by the tool from the other cases |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 6 rows | a start from a call or a field; a slice, a range, a call's list; a lambda over an outside value |
| [types-results.cases.toml](types-results.cases.toml) | types | positive, 8 rows | a tuple, list, dict, set, record, union, `Bool` and `Decimal` as the result |
| [types.matrix.toml](types.matrix.toml) | types | positive, matrix | items of every type of values.toml: none, one and two |
| [nest.cases.toml](nest.cases.toml) | nest | positive, 4 rows | in another fold's function and start, a condition, a template |
| [chain.cases.toml](chain.cases.toml) | chain | positive, 5 rows | after `map` and `filter`, `enumerate`, `sort`; then a number's methods |
| [places.cases.toml](places.cases.toml) | places | positive, 5 rows | a module constant, a method, a loop, a `match`'s subject, a task |
| [mix.cases.toml](mix.cases.toml) | mix | positive, 7 rows | a generic function, an error that ends it, a frozen list, union variants, optionals, a list of functions, sets joined |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 7 rows | order, one item, none, floats in order, the largest `Int`, 100,000 items, the list unchanged |
| [misuse.cases.toml](misuse.cases.toml) | misuse | negative, 6 rows | three parameters, a start of another type, an unhandled error, a dict, a ring, `reduce` |
| [fails.cases.toml](fails.cases.toml) | fails | failure, 3 rows | an overflow, a division by zero, an index out of range inside the function |
| [recipes-brackets-that-match](recipes-brackets-that-match.kav) | recipes | positive | fold walks over a formula's characters and keeps how many brackets are open, to say whether each one is closed. |
| [recipes-savings-year-after-year](recipes-savings-year-after-year.kav) | recipes | positive | Each year's payment is added and the year's interest worked out, year after year, with fold over the payments. |
| [recipes-the-longest-run-of-sunny-days](recipes-the-longest-run-of-sunny-days.kav) | recipes | positive | fold keeps the run of sunny days it is in and the longest one so far, in a record. |
| n/a | stages | | the spec checks none of its values while compiling (1.8 covers operators, indexes and `unwrap`, not this method), so known values and values worked out while running give the same result in every stage |
| [conformance: fold-goes-through-the-items-in-order](../../../conformance/14-standard-library/fold-goes-through-the-items-in-order.kav) | basic | conformance | lists, ranges, sets and streams; linked, not copied |
| [conformance: fold-needs-a-start-of-its-results-type](../../../conformance/14-standard-library/fold-needs-a-start-of-its-results-type.kav) | misuse | conformance | no start, a result of another type; linked, not copied |
