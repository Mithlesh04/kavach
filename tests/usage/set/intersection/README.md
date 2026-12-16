# set.intersection

`a.intersection(b)` gives a new set with the values in both, in `a`'s order. Neither set changes, and the new one has no limit ([14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-shared-hobbies](basic-shared-hobbies.kav) | basic | positive | intersection gives the hobbies two people share, in the first one's order. |
| n/a | forms | | it has one form: the method call |
| n/a | layout | | made by the tool from the other cases |
| [inputs-two-sets.cases.toml](../inputs-two-sets.cases.toml) | inputs | positive, 6 rows | the row `intersection-with-a-calls-result` |
| [types.cases.toml](types.cases.toml) | types | positive, rows from values | every type of values.toml |
| n/a | nest | | in a fold's function, in recipes |
| [chain-whether-any-is-shared](chain-whether-any-is-shared.kav) | chain | positive | is_empty after intersection says whether two sets share nothing. |
| n/a | places | | a method call is an expression: nest, chain and recipes show it in templates, loops and functions |
| n/a | mix | | the same as [union](../union/README.md)'s |
| [edges-two-sets.cases.toml](../edges-two-sets.cases.toml) | edges | positive, 24 rows | the rows `intersection-…`: empty sides, nothing shared, a larger set on either side |
| [edges-two-sets-with-nan](../edges-two-sets-with-nan.kav) | edges | positive | NaN is one value |
| [edges-no-limit-on-a-new-set.cases.toml](../edges-no-limit-on-a-new-set.cases.toml) | edges | positive, 4 rows | the row `intersection`: no limit |
| [misuse-two-sets.cases.toml](../misuse-two-sets.cases.toml) | misuse | negative, 9 rows | the rows `intersection-…`: `&`, one value |
| n/a | fails | | it has nothing that can fail |
| [recipes-hours-free-for-everyone](recipes-hours-free-for-everyone.kav) | recipes | positive | The hours at which everyone is free are found by intersecting each person's free hours, one after the other. |
| n/a | stages | | the spec checks none of its values while compiling (1.8 covers operators, indexes and `unwrap`, not this method), so known values and values worked out while running give the same result in every stage |
| [conformance: set-union-intersection-and-difference](../../../conformance/14-standard-library/set-union-intersection-and-difference.kav) | basic | conformance | the three, side by side; linked, not copied |
