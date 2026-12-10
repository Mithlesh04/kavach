# list.max

`items.max() -> T?` gives the largest item, by the order of [1.8](../../../../docs/spec/01-basics/08-operators.md#18-operators), or `none` for an empty list. It is for lists whose items have an order. `NaN` sorts after every number, so it is the largest ([14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-highest-score](basic-highest-score.kav) | basic | positive | the highest score |
| n/a | forms | | it has one form: the method call |
| n/a | layout | | made by the tool from the other cases |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 4 rows | a call result, a slice, a mapped list, `+` |
| [nest-each-row](nest-each-row.kav) | nest | positive | max inside map, optionals printed |
| [chain-longest-word](chain-longest-word.kav) | chain | positive | split, map, max |
| n/a | places | | a method call is an expression: nest and recipes show it in lambdas, loops and functions |
| [mix-with-features.cases.toml](mix-with-features.cases.toml) | mix | positive, 10 rows | if let in `for`, a match on none with a guard, tuples, nested lists, a Comparable bound, an ensure in an error function, task results, dict values, a test block, a frozen list |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 8 rows | one, negatives, Int and UInt64 limits, Bools, accents, scripts, lists |
| [misuse-key-argument](misuse-key-argument.kav) | misuse | negative | `max(key: …)` |
| n/a | fails | | max never fails while running |
| [recipes-highest-bid](recipes-highest-bid.kav) | recipes | positive | the highest bid wins |
| [recipes-longest-streak](recipes-longest-streak.kav) | recipes | positive | the longest run of days in a row |
| [recipes-hottest-day-per-city](recipes-hottest-day-per-city.kav) | recipes | positive | each city's highest reading, or none |
| n/a | stages | | it has no `require` on a number and never fails itself, so values known while compiling give nothing different from values worked out while running (1.8, 7.7) |
| [conformance: list-min-max-of-text-chars-and-tuples](../../../conformance/14-standard-library/list-min-max-of-text-chars-and-tuples.kav) | types | positive | text, Chars, tuples, empty list |
| [conformance: sort-puts-nan-last](../../../conformance/14-standard-library/sort-puts-nan-last.kav) | edges | positive | `NaN` is the largest |
| [conformance: list-max-needs-items-with-an-order](../../../conformance/14-standard-library/list-max-needs-items-with-an-order.kav) | misuse | negative | a list of records |
| [../sort/types.matrix.toml](../sort/types.matrix.toml) | types | positive, matrix | every built-in value type has an order: sort, sort_by, min, max, min_by and max_by agree on empty, one and many items |
