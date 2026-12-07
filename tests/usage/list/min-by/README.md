# list.min_by

`items.min_by(f: fn(T) -> K) -> T?` gives the item whose `f(item)` is smallest: the first one on a tie, and `none` for an empty list. The key must have an order (1.8) ([14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md#grouping-and-statistics)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-cheapest](basic-cheapest.kav) | basic | positive | the cheapest item |
| n/a | forms | | it has one form: the method call |
| n/a | layout | | made by the tool from the other cases |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 4 rows | `.field`, Int with a tie, tuple and text keys |
| n/a | types | | the item types it takes are in edges and in the group's shapes matrix |
| [nest-per-class](nest-per-class.kav) | nest | positive | min_by inside map |
| [chain-after-filter](chain-after-filter.kav) | chain | positive | filter, then min_by |
| n/a | places | | a method call is an expression: nest and recipes show it in lambdas, loops and functions |
| n/a | mix | | the recipes use it with other features |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 7 rows | empty, one, tie, Int8, Unicode, Bool and negated keys |
| [misuse-optional-result](misuse-optional-result.kav) | misuse | negative | the optional result used as a plain value |
| n/a | fails | | min_by fails only where its key does |
| [recipes-nearest-shop](recipes-nearest-shop.kav) | recipes | positive | the nearest shop |
| n/a | stages | | the spec checks none of its values while compiling (1.8 covers operators, indexes and `unwrap`, not this method), so a literal list and one worked out while running give the same result in every stage; an empty literal list gives `none` while running, not a compile error |
| [conformance: min-by-and-max-by-give-the-first-on-a-tie](../../../conformance/14-standard-library/min-by-and-max-by-give-the-first-on-a-tie.kav) | edges | positive | ties and an empty list |
| [conformance: max-by-puts-nan-last](../../../conformance/14-standard-library/max-by-puts-nan-last.kav) | edges | positive | NaN after every number |
| [conformance: min-by-needs-an-ordered-key](../../../conformance/14-standard-library/min-by-needs-an-ordered-key.kav) | misuse | negative | a record key with no order |
