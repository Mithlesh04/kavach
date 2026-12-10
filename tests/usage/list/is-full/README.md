# list.is_full

`xs.is_full() -> Bool` is `true` when a list with a limit holds as many items as its limit: its `max` in the type, or the `n` of `List.capacity(n)` ([2.2](../../../../docs/spec/02-types/02-collections.md)). A program checks it before a `push`, which panics on a full list.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-check-before-push](basic-check-before-push.kav) | basic | positive | push only while there is room |
| n/a | forms | | it has one form: the method call |
| n/a | layout | | made by the tool from the other cases |
| [inputs-capacity-list](inputs-capacity-list.kav) | inputs | positive | a list from List.capacity, before and after a push |
| [inputs-copy-keeps-limit](inputs-copy-keeps-limit.kav) | inputs | positive | a copy keeps the limit |
| n/a | types | | the item types it takes are in edges and in the group's shapes matrix |
| [nest-in-while](nest-in-while.kav) | nest | positive | `while not batch.is_full()` |
| [chain-capacity](chain-capacity.kav) | chain | positive | `List.capacity(n, first).is_full()` |
| n/a | places | | a method call is an expression: nest and recipes show it in lambdas, loops and functions |
| [mix-with-features.cases.toml](mix-with-features.cases.toml) | mix | positive, 8 rows | `break` out of a `for`, a method giving an optional, a tuple in `match`, an error function with `try`, a generic bound, `List.capacity` in tasks, a dict of limited lists through `inout`, an example |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | max 0, max 1, one short, nested |
| [misuse-argument](misuse-argument.kav) | misuse | negative | `is_full(2)` is refused |
| [recipes-seats-and-a-waiting-list](recipes-seats-and-a-waiting-list.kav) | recipes | positive | seats, then a waiting list |
| [recipes-upload-in-batches](recipes-upload-in-batches.kav) | recipes | positive | files sent in batches of two |
| [recipes-parking-lot-sign](recipes-parking-lot-sign.kav) | recipes | positive | cars parked until the lot is full |
| n/a | stages | | is_full never fails, and gives the same answer at every stage |
| [conformance: capacity-holds-at-most-n](../../../conformance/02-types/capacity-holds-at-most-n.kav) | basic | positive | is_full on capacity collections |
| [conformance: a-push-past-a-limit-in-the-type-panics](../../../conformance/02-types/a-push-past-a-limit-in-the-type-panics.kav) | fails | failure | a push when is_full is true |
