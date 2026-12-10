# set.to_list

`s.to_list() -> [T]` gives the set's values as a list, in insertion order ([14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md)). It is a new collection, so it has no limit. A set has no order, so sorting goes through it: `s.to_list().sort()` (1.8).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-insertion-order](basic-insertion-order.kav) | basic | positive | values in the order first added |
| n/a | forms | | it has one form: the method call |
| n/a | layout | | made by the tool from the other cases |
| [inputs-map-result](inputs-map-result.kav) | inputs | positive | the result of map |
| [types.matrix.toml](types.matrix.toml) | types | positive, matrix | every built-in value type; the sample alone, with another, and missing |
| [nest-in-index](nest-in-index.kav) | nest | positive | indexed by position |
| [chain-sort](chain-sort.kav) | chain | positive | to_list, then sort |
| n/a | places | | a method call is an expression: nest and recipes show it in lambdas, loops and functions |
| [mix-podium-with-enumerate-and-break.cases.toml](mix-podium-with-enumerate-and-break.cases.toml) | mix | positive, 5 rows | `enumerate` in a `for` loop with `break`, then `get` and `??` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 6 rows | empty, one, Unicode, tuples, sets, optionals |
| [edges-no-limit](edges-no-limit.kav) | edges | positive | the list of a full set can grow |
| [misuse-wrong-item-type](misuse-wrong-item-type.kav) | misuse | negative | stored as a list of another type |
| n/a | fails | | it never fails while running |
| [recipes-sorted-tags](recipes-sorted-tags.kav) | recipes | positive | the tags of all posts, sorted |
| [recipes-podium-of-scores](recipes-podium-of-scores.kav) | recipes | positive | the top three different scores and who got them |
| [recipes-merge-mailing-lists](recipes-merge-mailing-lists.kav) | recipes | positive | two mailing lists merged without repeats |
| n/a | stages | | the spec checks none of its values while compiling (1.8 covers operators, indexes and `unwrap`, not this method), so values known while compiling and values worked out while running give the same result in every stage |
| [conformance: removing-a-key-keeps-the-order-of-the-rest](../../../conformance/02-types/removing-a-key-keeps-the-order-of-the-rest.kav) | edges | positive | order kept in a large set |
