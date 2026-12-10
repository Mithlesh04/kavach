# dict.is_full

`d.is_full() -> Bool` says whether a dict with a limit, `{K: V}<max: n>` or one made by `Dict.capacity(n)`, holds `n` keys ([2.2](../../../../docs/spec/02-types/02-collections.md)). Changing a key it holds is not adding, so a full dict may still change its values.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-seats](basic-seats.kav) | basic | positive | false, then true after a key is added |
| n/a | forms | | it has one form: the method call |
| n/a | layout | | made by the tool from the other cases |
| [inputs-capacity](inputs-capacity.kav) | inputs | positive | a dict made by `Dict.capacity` |
| n/a | types | | the item types it takes are in edges and in the group's shapes matrix |
| [nest-in-if](nest-in-if.kav) | nest | positive | checked before adding a key |
| n/a | chain | | it gives a `Bool`, which has no methods to chain |
| n/a | places | | a method call is an expression: nest and recipes show it in lambdas, loops and functions |
| [mix-limited-dict-in-a-record.cases.toml](mix-limited-dict-in-a-record.cases.toml) | mix | positive, 4 rows | a record's limited dict field filled in a loop |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 6 rows | max 0, max 1, inferred types, equal float keys, max 100 |
| [misuse-argument](misuse-argument.kav) | misuse | negative | an argument given |
| n/a | fails | | it never fails while running |
| [recipes-limit-sessions](recipes-limit-sessions.kav) | recipes | positive | at most two sessions |
| [recipes-parking-lot](recipes-parking-lot.kav) | recipes | positive | cars parked until the lot is full |
| [recipes-order-book-levels](recipes-order-book-levels.kav) | recipes | positive | an order book that keeps a few price levels |
| n/a | stages | | the spec checks none of its values while compiling (1.8 covers operators, indexes and `unwrap`, not this method), so values known while compiling and values worked out while running give the same result in every stage |
| [conformance: a-limit-in-the-type-holds-at-most-max](../../../conformance/02-types/a-limit-in-the-type-holds-at-most-max.kav) | basic | positive | a dict of at most 2 |
| [conformance: capacity-holds-at-most-n](../../../conformance/02-types/capacity-holds-at-most-n.kav) | inputs | positive | `Dict.capacity(n, first)` |
