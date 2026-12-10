# set.filter

`s.filter(test: fn(T) -> Bool) -> Set<T>` gives a new set of the values that pass `test`, in insertion order ([14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-in-stock](basic-in-stock.kav) | basic | positive | amounts over 100 |
| n/a | forms | | it has one form: the method call |
| n/a | layout | | made by the tool from the other cases |
| [inputs-named-function](inputs-named-function.kav) | inputs | positive | a named function |
| [types.matrix.toml](types.matrix.toml) | types | positive, matrix | every built-in value type but the floats, whose `==` with 2.5 warns (1.8); the sample alone, with another, and missing |
| [types-float.matrix.toml](types-float.matrix.toml) | types | warning, matrix | `Float` and `Float32`, whose `==` with 2.5 warns (1.8); the sample alone, with another, and missing |
| [nest-in-any](nest-in-any.kav) | nest | positive | inside a list's any |
| [chain-to-list-sort](chain-to-list-sort.kav) | chain | positive | filter, to_list, sort |
| n/a | places | | a method call is an expression: nest and recipes show it in lambdas, loops and functions |
| [mix-in-a-spawned-task.cases.toml](mix-in-a-spawned-task.cases.toml) | mix | positive, 4 rows | in a spawned task, `.wait()` with `catch`, `??` on a dict |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 6 rows | empty, none pass, all pass, Unicode, tuples, optionals |
| [misuse-test-gives-int](misuse-test-gives-int.kav) | misuse | negative | a test giving a number |
| n/a | fails | | it fails only where its lambda does |
| [recipes-friends-online](recipes-friends-online.kav) | recipes | positive | friends online now |
| [recipes-tags-that-need-review](recipes-tags-that-need-review.kav) | recipes | positive | the tags of posts not yet approved |
| [recipes-certificates-for-students](recipes-certificates-for-students.kav) | recipes | positive | passed students split by attendance |
| n/a | stages | | the spec checks none of its values while compiling (1.8 covers operators, indexes and `unwrap`, not this method), so values known while compiling and values worked out while running give the same result in every stage |
| [conformance: set-map-and-filter-give-sets](../../../conformance/14-standard-library/set-map-and-filter-give-sets.kav) | basic | positive | filter on many kinds of sets |
