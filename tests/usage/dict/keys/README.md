# dict.keys

`d.keys()` gives the dict's keys, in the order they were first added ([2.2](../../../../docs/spec/02-types/02-collections.md)). It is a new collection, so it has no limit, whatever the dict's.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-insertion-order](basic-insertion-order.kav) | basic | positive | keys in insertion order, not sorted |
| n/a | forms | | it has one form: the method call |
| n/a | layout | | made by the tool from the other cases |
| [inputs-call-result](inputs-call-result.kav) | inputs | positive | keys of a function's result |
| [types.matrix.toml](types.matrix.toml) | types | positive, matrix | keys of every built-in value type; empty, one key and two |
| [nest-in-for](nest-in-for.kav) | nest | positive | walked by a `for` |
| [chain-sort-and-join](chain-sort-and-join.kav) | chain | positive | keys, sort, join |
| n/a | places | | a method call is an expression: nest and recipes show it in lambdas, loops and functions |
| [mix-nested-dicts-in-a-for.cases.toml](mix-nested-dicts-in-a-for.cases.toml) | mix | positive, 5 rows | the keys of inner dicts in a `for`, and through `?.` |
| [mix-example-clause](mix-example-clause.kav) | mix | positive | sorted keys checked by `example` clauses |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | empty, one, Unicode, tuples, Bools |
| [edges-no-limit](edges-no-limit.kav) | edges | positive | the keys of a full dict can grow |
| [misuse-keys-as-text](misuse-keys-as-text.kav) | misuse | negative | stored as one `String` |
| n/a | fails | | it never fails while running |
| [recipes-missing-settings](recipes-missing-settings.kav) | recipes | positive | settings missing from a file |
| [recipes-csv-header-from-rows](recipes-csv-header-from-rows.kav) | recipes | positive | a CSV header taken from the first row's keys |
| [recipes-stale-feature-flags](recipes-stale-feature-flags.kav) | recipes | positive | feature flags no code reads any more |
| n/a | stages | | the spec checks none of its values while compiling (1.8 covers operators, indexes and `unwrap`, not this method), so values known while compiling and values worked out while running give the same result in every stage |
| [conformance: map-methods-read-keys-and-values](../../../conformance/02-types/map-methods-read-keys-and-values.kav) | basic | positive | keys in insertion order |
| [conformance: removing-a-key-keeps-the-order-of-the-rest](../../../conformance/02-types/removing-a-key-keeps-the-order-of-the-rest.kav) | edges | positive | order kept after removing |
