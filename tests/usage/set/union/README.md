# set.union

`a.union(b)` gives a new set with the values in either: `a`'s in their order, then those only `b` has, in `b`'s. Neither set changes, and the new one has no limit ([14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-all-the-tags](basic-all-the-tags.kav) | basic | positive | union gives the tags that are on either of two posts, each once. |
| [forms-kept-in-the-same-variable](forms-kept-in-the-same-variable.kav) | forms | positive | union changes neither set: to add a whole set to a variable, give the variable the result. |
| n/a | layout | | made by the tool from the other cases |
| [inputs-two-sets.cases.toml](../inputs-two-sets.cases.toml) | inputs | positive, 6 rows | the rows `union-…`: a set written in the call, itself, on a frozen set |
| [types.cases.toml](types.cases.toml) | types | positive, rows from values | every type of values.toml, one value in both sets |
| n/a | nest | | in a fold's function and in a chain, in mix and chain |
| [chain.cases.toml](chain.cases.toml) | chain | positive, 5 rows | a third set, sorted, counted, without the shared values, compared |
| n/a | places | | a method call is an expression: nest, chain and recipes show it in templates, loops and functions |
| [mix.cases.toml](mix.cases.toml) | mix | positive, 3 rows | a generic function, a record's field with `with`, two tasks |
| [edges-two-sets.cases.toml](../edges-two-sets.cases.toml) | edges | positive, 24 rows | the rows `union-…`: empty sides, the same values, shared ones in between, zeros, Unicode |
| [edges-two-sets-with-nan](../edges-two-sets-with-nan.kav) | edges | positive | NaN is one value |
| [edges-no-limit-on-a-new-set.cases.toml](../edges-no-limit-on-a-new-set.cases.toml) | edges | positive, 4 rows | the rows `union…`: no limit, though the first set is full |
| [misuse-two-sets.cases.toml](../misuse-two-sets.cases.toml) | misuse | negative, 9 rows | the rows `union-…`: a list, another type, `|`, `+`, two sets at once |
| n/a | fails | | it has nothing that can fail |
| [recipes-who-to-tell](recipes-who-to-tell.kav) | recipes | positive | Everyone who follows a page or wrote a comment is told once, the writer left out. |
| n/a | stages | | the spec checks none of its values while compiling (1.8 covers operators, indexes and `unwrap`, not this method), so known values and values worked out while running give the same result in every stage |
| [conformance: set-union-intersection-and-difference](../../../conformance/14-standard-library/set-union-intersection-and-difference.kav) | basic | conformance | the three, side by side; linked, not copied |
