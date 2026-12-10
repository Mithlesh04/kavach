# list.median

`items.median(f: fn(T) -> N) -> Float?` gives the middle `f(item)` in sorted order, halfway between the two middle ones for an even count, and `none` for an empty list. It sorts as `sort` does, NaN last. Whole numbers and `Float` give a `Float` ([14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md#grouping-and-statistics)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-middle-value](basic-middle-value.kav) | basic | positive | the middle wait |
| n/a | forms | | it has one form: the method call |
| n/a | layout | | made by the tool from the other cases |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 4 rows | `.field`, an Int field, negation, multiplication |
| [nest-per-class](nest-per-class.kav) | nest | positive | median inside map |
| [chain-after-map](chain-after-map.kav) | chain | positive | map, then median |
| n/a | places | | a method call is an expression: nest and recipes show it in lambdas, loops and functions |
| [mix-with-features.cases.toml](mix-with-features.cases.toml) | mix | positive, 8 rows | if let over dict values, a match with a guard, a field after filter, an error function with `try`, a generic key, tasks, an example, after a while loop |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 6 rows | one, two, unsorted, repeated, Int8 limits, floats |
| [misuse-text-values](misuse-text-values.kav) | misuse | negative | a lambda giving text |
| n/a | fails | | median fails only where its lambda does |
| [recipes-typical-house-price](recipes-typical-house-price.kav) | recipes | positive | the typical price next to the mean |
| [recipes-commute-with-one-bad-day](recipes-commute-with-one-bad-day.kav) | recipes | positive | median and mean of commutes with one slow day |
| [recipes-median-pay-per-team](recipes-median-pay-per-team.kav) | recipes | positive | each team's median pay, or no one yet |
| n/a | stages | | the spec checks none of its values while compiling (1.8 covers operators, indexes and `unwrap`, not this method), so a literal list and one worked out while running give the same result in every stage; an empty or too short literal list gives `none` while running, not a compile error |
| [conformance: median-is-halfway-for-an-even-count](../../../conformance/14-standard-library/median-is-halfway-for-an-even-count.kav) | edges | positive | odd and even counts, an empty list |
| [conformance: mean-keeps-float32-and-decimal](../../../conformance/14-standard-library/mean-keeps-float32-and-decimal.kav) | types | positive | Float32 and Decimal |
