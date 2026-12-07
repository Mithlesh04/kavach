# list.unique

`items.unique() -> [T]` gives each item once, in the order first seen: `[3, 1, 3].unique()` is `[3, 1]`. Items compare as `==` does ([14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md#grouping-and-statistics)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-tags](basic-tags.kav) | basic | positive | each tag once |
| n/a | forms | | it has one form: the method call |
| n/a | layout | | made by the tool from the other cases |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 4 rows | a call's result, a slice, `+`, a mapped list |
| n/a | types | | the item types it takes are in edges and in the group's shapes matrix |
| [nest-per-row](nest-per-row.kav) | nest | positive | unique inside map |
| [chain-then-sort](chain-then-sort.kav) | chain | positive | unique, then sort |
| n/a | places | | a method call is an expression: nest and recipes show it in lambdas, loops and functions |
| n/a | mix | | the recipes use it with other features |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 8 rows | empty, one, equal, Unicode, tuples, optionals, Bools, UInt8 limits |
| [misuse-drop-duplicates](misuse-drop-duplicates.kav) | misuse | negative | pandas' `drop_duplicates` |
| [misuse-key-given](misuse-key-given.kav) | misuse | negative | a key given to unique |
| n/a | fails | | unique never fails |
| [recipes-distinct-visitors](recipes-distinct-visitors.kav) | recipes | positive | the people who visited |
| n/a | stages | | the spec checks none of its values while compiling (1.8 covers operators, indexes and `unwrap`, not this method), so a literal list and one worked out while running give the same result in every stage |
| [conformance: unique-keeps-the-first-of-each](../../../conformance/14-standard-library/unique-keeps-the-first-of-each.kav) | basic | positive | the first of each, lists as items |
| [conformance: distinct-names-unique](../../../conformance/14-standard-library/distinct-names-unique.kav) | misuse | negative | `distinct` names unique |
| [conformance: collections-unique-and-counts-are-list-methods](../../../conformance/14-standard-library/collections-unique-and-counts-are-list-methods.kav) | misuse | negative | `collections.unique` names unique |
