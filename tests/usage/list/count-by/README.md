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
| n/a | mix | | the recipes use it with other features |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 7 rows | empty, one, equal, Unicode, list keys, optionals, Bools |
| [misuse-no-key](misuse-no-key.kav) | misuse | negative | count_by with no key |
| n/a | fails | | it fails only where its lambda does |
| [recipes-visits-per-day](recipes-visits-per-day.kav) | recipes | positive | a bar chart of visits per day |
| n/a | stages | | the spec checks none of its values while compiling (1.8 covers operators, indexes and `unwrap`, not this method), so a literal list and one worked out while running give the same result in every stage |
| [conformance: count-by-counts-each-key](../../../conformance/14-standard-library/count-by-counts-each-key.kav) | basic | positive | word counts |
| [conformance: group-by-keys-compare-as-dict-keys](../../../conformance/14-standard-library/group-by-keys-compare-as-dict-keys.kav) | edges | positive | `0.0` and `-0.0` count as one key |
| [conformance: a-range-groups-and-averages](../../../conformance/14-standard-library/a-range-groups-and-averages.kav) | types | positive | count_by on a range |
| [conformance: value-counts-names-count-by](../../../conformance/14-standard-library/value-counts-names-count-by.kav) | misuse | negative | `value_counts` names count_by |
| [conformance: collections-unique-and-counts-are-list-methods](../../../conformance/14-standard-library/collections-unique-and-counts-are-list-methods.kav) | misuse | negative | `collections.counts` names count_by |
