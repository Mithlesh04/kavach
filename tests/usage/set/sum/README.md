# set.sum

`s.sum(f: fn(T) -> N) -> N` adds `f` of each value, in insertion order, for any number type `N` ([14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md)). An empty set's sum is the zero of `N`: `0`, or `0.0` for a `Float`. A set's float sum is exact and rounded once, as a list's is; the sum of whole numbers with limits is an `Int`, and one past the largest `Int` panics.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-total-length](basic-total-length.kav) | basic | positive | the lengths of three different words |
| n/a | forms | | it has one form: the method call |
| n/a | layout | | made by the tool from the other cases |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 3 rows | named function, lambdas to Int and Float |
| [inputs-field-lambda](inputs-field-lambda.kav) | inputs | positive | `.grams` on a set of records |
| n/a | types | | the item types it takes are in edges and in the group's shapes matrix |
| [nest-in-map](nest-in-map.kav) | nest | positive | inside a list's map |
| [chain-abs](chain-abs.kav) | chain | positive | sum, then abs |
| n/a | places | | a method call is an expression: nest and recipes show it in lambdas, loops and functions |
| [mix-a-generic-with-an-example.cases.toml](mix-a-generic-with-an-example.cases.toml) | mix | positive, 4 rows | a generic function with a `Number` bound, a `require` and an `example` line |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | empty Int and Float, equal values, exact float sums |
| [misuse-text-sum](misuse-text-sum.kav) | misuse | negative | a lambda giving text |
| [fails-overflow](fails-overflow.kav) | fails | failure | a sum past the largest `Int` |
| [recipes-badge-points](recipes-badge-points.kav) | recipes | positive | points for the badges earned |
| [recipes-parcel-weight](recipes-parcel-weight.kav) | recipes | positive | the weight of a parcel's distinct items |
| [recipes-skill-points](recipes-skill-points.kav) | recipes | positive | skills learned within a points budget |
| n/a | stages | | a whole-number sum that leaves its type panics while running even with known values: the compile-time check of 1.8 covers `+`, `-` and `*`, not `sum` |
| [conformance: sets-walk-like-lists](../../../conformance/14-standard-library/sets-walk-like-lists.kav) | basic | positive | sums of numbers, text lengths, an empty set |
