# list.describe

`items.describe(f: fn(T) -> N) -> Summary?` sums up `f(item)` in an anonymous record (2.14): `count`, `mean`, `std` (`none` for one value), `min`, `q1`, `median`, `q3`, `max`, all `Float`s but `count`. It is `none` for an empty list. The quartiles are at position `p × (count − 1)` of the sorted values, or that far between two neighbours ([14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md#grouping-and-statistics)).

The cases print single fields.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-five-values](basic-five-values.kav) | basic | positive | the summary of 1 to 5 |
| n/a | forms | | it has one form: the method call |
| n/a | layout | | made by the tool from the other cases |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 4 rows | `.field`, an Int field, division, negation |
| n/a | types | | the item types it takes are in edges and in the group's shapes matrix |
| [nest-largest-per-group](nest-largest-per-group.kav) | nest | positive | describe inside map |
| [chain-quartiles-after-filter](chain-quartiles-after-filter.kav) | chain | positive | filter, then the quartiles |
| n/a | places | | a method call is an expression: nest and recipes show it in lambdas, loops and functions |
| [mix-with-features.cases.toml](mix-with-features.cases.toml) | mix | positive, 10 rows | `if let`, a match guard on `std`, groups of records, an error function with `try`, a `Number` bound, tasks, dict values in a template, examples, a method with a test block, a frozen list |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | one, two, unsorted, Int8 limits, floats |
| [misuse-text-values](misuse-text-values.kav) | misuse | negative | a lambda giving text |
| n/a | fails | | describe fails only where its lambda does |
| [recipes-summarise-response-times](recipes-summarise-response-times.kav) | recipes | positive | the median and slowest response time |
| [recipes-delivery-times-report](recipes-delivery-times-report.kav) | recipes | positive | a report of delivery times, or none yet |
| [recipes-compare-prices-of-shops](recipes-compare-prices-of-shops.kav) | recipes | positive | each shop's price range and median |
| n/a | stages | | the spec checks none of its values while compiling (1.8 covers operators, indexes and `unwrap`, not this method), so a literal list and one worked out while running give the same result in every stage; an empty or too short literal list gives `none` while running, not a compile error |
| [conformance: describe-gives-a-summary](../../../conformance/14-standard-library/describe-gives-a-summary.kav) | basic | positive | the whole summary; empty and one value |
