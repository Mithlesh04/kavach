# list.max_by

`items.max_by(f: fn(T) -> K) -> T?` gives the item whose `f(item)` is largest: the first one on a tie, and `none` for an empty list. The key must have an order (1.8) ([14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md#grouping-and-statistics)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-best-score](basic-best-score.kav) | basic | positive | the best score |
| n/a | forms | | it has one form: the method call |
| n/a | layout | | made by the tool from the other cases |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 4 rows | `.field`, Int, tuple and text keys |
| [nest-per-row](nest-per-row.kav) | nest | positive | max_by inside map |
| [chain-winner-upper](chain-winner-upper.kav) | chain | positive | max_by, a default, a field, upper |
| n/a | places | | a method call is an expression: nest and recipes show it in lambdas, loops and functions |
| [mix-with-features.cases.toml](mix-with-features.cases.toml) | mix | positive, 9 rows | `?.` on a tie, a tuple key matched, a Comparable key bound, an error function with `try`, dict values of tuples, tasks, a method's closure, an example, a union's payload |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 7 rows | one, tie, Int8, Unicode, Bool, negated and list keys |
| [misuse-set-key](misuse-set-key.kav) | misuse | negative | a set as the key |
| n/a | fails | | max_by fails only where its key does |
| [recipes-top-seller](recipes-top-seller.kav) | recipes | positive | the top-selling product |
| [recipes-longest-word](recipes-longest-word.kav) | recipes | positive | the longest word of a sentence, first on a tie |
| [recipes-best-day-for-sales](recipes-best-day-for-sales.kav) | recipes | positive | the day of the week with the most sales |
| n/a | stages | | the spec checks none of its values while compiling (1.8 covers operators, indexes and `unwrap`, not this method), so a literal list and one worked out while running give the same result in every stage; an empty literal list gives `none` while running, not a compile error |
| [conformance: min-by-and-max-by-give-the-first-on-a-tie](../../../conformance/14-standard-library/min-by-and-max-by-give-the-first-on-a-tie.kav) | edges | positive | ties and an empty list |
| [conformance: max-by-puts-nan-last](../../../conformance/14-standard-library/max-by-puts-nan-last.kav) | edges | positive | NaN after every number |
| [conformance: a-range-groups-and-averages](../../../conformance/14-standard-library/a-range-groups-and-averages.kav) | types | positive | max_by on a range |
| [../sort/types.matrix.toml](../sort/types.matrix.toml) | types | positive, matrix | every built-in value type has an order: sort, sort_by, min, max, min_by and max_by agree on empty, one and many items |
