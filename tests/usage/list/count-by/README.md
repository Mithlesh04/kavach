# list.count_by

`items.count_by(key: fn(T) -> K) -> {K: Int}` gives how many items have each `key(item)`, keys in the order first seen. `items.count_by(x => x)` counts the items themselves ([14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md#grouping-and-statistics)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-votes](basic-votes.kav) | basic | positive | counting votes |
| n/a | forms | | it has one form: the method call |
| n/a | layout | | made by the tool from the other cases |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 4 rows | `.field`, Int, Bool and tuple keys |
| [nest-per-row](nest-per-row.kav) | nest | positive | count_by inside map |
| [chain-most-common](chain-most-common.kav) | chain | positive | counts sorted, most common first |
| n/a | places | | a method call is an expression: nest and recipes show it in lambdas, loops and functions |
| [mix-with-features.cases.toml](mix-with-features.cases.toml) | mix | positive, 10 rows | a match with a guard, a chain over records, `if let`, an error function with `try`, a generic function, merged from tasks, an example, a range in `for`, a method with a test block, tuple keys taken apart |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 7 rows | empty, one, equal, Unicode, list keys, optionals, Bools |
| [misuse-no-key](misuse-no-key.kav) | misuse | negative | count_by with no key |
| n/a | fails | | it fails only where its lambda does |
| [recipes-visits-per-day](recipes-visits-per-day.kav) | recipes | positive | a bar chart of visits per day |
| [recipes-sales-per-region](recipes-sales-per-region.kav) | recipes | positive | sales records counted per region with `.region` |
| [recipes-top-words-in-reviews](recipes-top-words-in-reviews.kav) | recipes | positive | the two most used words in reviews |
| n/a | stages | | the spec checks none of its values while compiling (1.8 covers operators, indexes and `unwrap`, not this method), so a literal list and one worked out while running give the same result in every stage |
| [conformance: count-by-counts-each-key](../../../conformance/14-standard-library/count-by-counts-each-key.kav) | basic | positive | word counts |
| [conformance: group-by-keys-compare-as-dict-keys](../../../conformance/14-standard-library/group-by-keys-compare-as-dict-keys.kav) | edges | positive | `0.0` and `-0.0` count as one key |
| [conformance: a-range-groups-and-averages](../../../conformance/14-standard-library/a-range-groups-and-averages.kav) | types | positive | count_by on a range |
| [conformance: value-counts-names-count-by](../../../conformance/14-standard-library/value-counts-names-count-by.kav) | misuse | negative | `value_counts` names count_by |
| [conformance: collections-unique-and-counts-are-list-methods](../../../conformance/14-standard-library/collections-unique-and-counts-are-list-methods.kav) | misuse | negative | `collections.counts` names count_by |
| [types.matrix.toml](types.matrix.toml) | types | positive, matrix | every built-in value type but the floats (their `==` warns), empty, one and many items |
| [types-float.matrix.toml](types-float.matrix.toml) | types | warning, matrix | `Float` and `Float32`, whose `==` warns (1.8), empty, one and many items |
