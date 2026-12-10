# set.is_empty

`s.is_empty() -> Bool` says whether the set holds no values ([14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md)). A set holding `none`, an empty set or empty text is not empty.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-no-tags](basic-no-tags.kav) | basic | positive | an empty set and one with a tag |
| n/a | forms | | it has one form: the method call |
| n/a | layout | | made by the tool from the other cases |
| [inputs-filter-result](inputs-filter-result.kav) | inputs | positive | the result of filter |
| [types.matrix.toml](types.matrix.toml) | types | positive, matrix | every built-in value type; the sample alone, with another, and missing |
| [nest-in-if](nest-in-if.kav) | nest | positive | inside an if expression |
| n/a | chain | | it gives a `Bool`, which has no methods to chain |
| n/a | places | | a method call is an expression: nest and recipes show it in lambdas, loops and functions |
| [mix-guard-in-a-match-on-an-optional.cases.toml](mix-guard-in-a-match-on-an-optional.cases.toml) | mix | positive, 4 rows | the guard of a `match` on the optional `dict.get` gives |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | none, an empty set, max 0, empty text |
| [edges-after-removing-all](edges-after-removing-all.kav) | edges | positive | empty again after remove |
| [misuse-compare-with-zero](misuse-compare-with-zero.kav) | misuse | negative | compared with 0 |
| n/a | fails | | it never fails while running |
| [recipes-common-free-time](recipes-common-free-time.kav) | recipes | positive | no free time in common |
| [recipes-pending-reviews](recipes-pending-reviews.kav) | recipes | positive | pull requests ready once no reviewer is left |
| [recipes-allergens-in-a-dish](recipes-allergens-in-a-dish.kav) | recipes | positive | a dish checked against each guest's allergies |
| n/a | stages | | the spec checks none of its values while compiling (1.8 covers operators, indexes and `unwrap`, not this method), so values known while compiling and values worked out while running give the same result in every stage |
| [conformance: set-methods-on-empty-and-missing-values](../../../conformance/14-standard-library/set-methods-on-empty-and-missing-values.kav) | basic | positive | an empty set and one with values |
