# set.difference

`a.difference(b)` gives a new set with the values of `a` that aren't in `b`, in `a`'s order. Neither set changes, and the new one has no limit ([14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-what-is-missing](basic-what-is-missing.kav) | basic | positive | difference gives what a recipe needs and the kitchen doesn't have. |
| n/a | forms | | it has one form: the method call |
| n/a | layout | | made by the tool from the other cases |
| [inputs-two-sets.cases.toml](../inputs-two-sets.cases.toml) | inputs | positive, 6 rows | the rows `difference-…`: a record's field, a dict's entry with `??` |
| [types.cases.toml](types.cases.toml) | types | positive, rows from values | every type of values.toml |
| n/a | nest | | on a union's result, in [union](../union/README.md)'s recipes |
| [chain-the-other-way-round](chain-the-other-way-round.kav) | chain | positive | The two differences of two sets hold other values, and joined they are the values only one set has. |
| n/a | places | | a method call is an expression: nest, chain and recipes show it in templates, loops and functions |
| n/a | mix | | the same as [union](../union/README.md)'s |
| [edges-two-sets.cases.toml](../edges-two-sets.cases.toml) | edges | positive, 24 rows | the rows `difference-…`: empty sides, values only the second has, zeros, tuples |
| [edges-two-sets-with-nan](../edges-two-sets-with-nan.kav) | edges | positive | NaN is one value |
| [edges-no-limit-on-a-new-set.cases.toml](../edges-no-limit-on-a-new-set.cases.toml) | edges | positive, 4 rows | the row `difference`: no limit |
| [misuse-two-sets.cases.toml](../misuse-two-sets.cases.toml) | misuse | negative, 9 rows | the rows `difference-…`: `-`, on a list |
| n/a | fails | | it has nothing that can fail |
| [recipes-what-changed-between-two-days](recipes-what-changed-between-two-days.kav) | recipes | positive | Two days' lists of files are compared: what is new, and what is gone. |
| n/a | stages | | the spec checks none of its values while compiling (1.8 covers operators, indexes and `unwrap`, not this method), so known values and values worked out while running give the same result in every stage |
| [conformance: set-union-intersection-and-difference](../../../conformance/14-standard-library/set-union-intersection-and-difference.kav) | basic | conformance | the three, side by side; linked, not copied |
