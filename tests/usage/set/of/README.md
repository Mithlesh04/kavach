# set.of

`Set.of(a, b, …) -> Set<T>` makes a set of the values, each held once, in the order first given ([14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md), [2.2](../../../../docs/spec/02-types/02-collections.md)). Values are compared as `==` compares, with 0.0 and -0.0 one value and NaN one value.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-tags](basic-tags.kav) | basic | positive | a tag given twice is held once |
| n/a | forms | | it has one form: the method call |
| n/a | layout | | made by the tool from the other cases |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 5 rows | variables, expressions, calls, list items |
| n/a | types | | the item types it takes are in edges and in the group's shapes matrix |
| [nest-set-of-sets](nest-set-of-sets.kav) | nest | positive | sets inside a set |
| [chain-map-len](chain-map-len.kav) | chain | positive | Set.of, map, len |
| n/a | places | | a method call is an expression: nest and recipes show it in lambdas, loops and functions |
| n/a | mix | | the recipes use it with other features |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 9 rows | empty, one, equal values, -0.0, Unicode, case, dicts, Int8 limits, none |
| [misuse-two-types](misuse-two-types.kav) | misuse | negative | a number and text in one set |
| n/a | fails | | it never fails while running |
| [recipes-check-a-status](recipes-check-a-status.kav) | recipes | positive | a status checked against valid ones |
| [stages-known-values](stages-known-values.kav) | stages | positive | equal known values count once against `max: 1` |
| n/a | stages | | values worked out while running against a `max`: the spec doesn't say whether they count as written (a compile error) or are checked while running (an open question) |
| [conformance: sets-hold-equal-values-once](../../../conformance/14-standard-library/sets-hold-equal-values-once.kav) | edges | positive | equal lists, tuples, records and dicts |
| [conformance: sets-hold-each-value-once](../../../conformance/14-standard-library/sets-hold-each-value-once.kav) | basic | positive | insertion order |
