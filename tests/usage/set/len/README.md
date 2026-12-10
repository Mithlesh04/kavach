# set.len

`s.len() -> Int` gives how many values the set holds; equal values count once ([14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-count-values](basic-count-values.kav) | basic | positive | four names, one repeated |
| n/a | forms | | it has one form: the method call |
| n/a | layout | | made by the tool from the other cases |
| [inputs-call-result](inputs-call-result.kav) | inputs | positive | a function's result |
| [types.matrix.toml](types.matrix.toml) | types | positive, matrix | every built-in value type; the sample alone, with another, and missing |
| [nest-in-condition](nest-in-condition.kav) | nest | positive | compared with a list's len |
| [chain-is-odd](chain-is-odd.kav) | chain | positive | len, then is_odd |
| n/a | places | | a method call is an expression: nest and recipes show it in lambdas, loops and functions |
| [mix-a-generic-over-a-list-of-sets.cases.toml](mix-a-generic-over-a-list-of-sets.cases.toml) | mix | positive, 6 rows | a generic function over a list of sets, a tuple taken apart |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | empty, zeros, nested, tuples, full |
| [misuse-len-function](misuse-len-function.kav) | misuse | negative | `len(tags)` is refused |
| n/a | fails | | it never fails while running |
| [recipes-count-distinct-colours](recipes-count-distinct-colours.kav) | recipes | positive | different colours in a picture |
| [recipes-daily-active-users](recipes-daily-active-users.kav) | recipes | positive | different users on each day |
| [recipes-pangram-check](recipes-pangram-check.kav) | recipes | positive | a sentence checked for every letter |
| n/a | stages | | the spec checks none of its values while compiling (1.8 covers operators, indexes and `unwrap`, not this method), so values known while compiling and values worked out while running give the same result in every stage |
| [conformance: sets-hold-each-value-once](../../../conformance/14-standard-library/sets-hold-each-value-once.kav) | basic | positive | len after add and remove |
