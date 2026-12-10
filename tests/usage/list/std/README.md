# list.std

`items.std(f: fn(T) -> N, correction: Int = 1) -> Float?` gives the standard deviation of `f(item)`: the square root of `var` with the same `correction`, and `none` when the count is not above `correction` ([14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md#grouping-and-statistics)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-spread](basic-spread.kav) | basic | positive | the spread of three waits |
| n/a | forms | | it has one form: the method call |
| n/a | layout | | made by the tool from the other cases |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 5 rows | default, scaled, negated, Float, `correction: 2` |
| n/a | types | | the item types it takes are in edges and in the group's shapes matrix |
| [nest-per-team](nest-per-team.kav) | nest | positive | std inside map |
| [chain-after-map](chain-after-map.kav) | chain | positive | map, then std |
| n/a | places | | a method call is an expression: nest and recipes show it in lambdas, loops and functions |
| [mix-with-features.cases.toml](mix-with-features.cases.toml) | mix | positive, 10 rows | groups in `for`, `if let` and a named correction, a `match` with a guard, a `Number` bound, an error function with `try`, tasks, a method, dict values, an example, a test block |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 6 rows | empty, one, equal, floats, 0 and 10 |
| [misuse-no-lambda](misuse-no-lambda.kav) | misuse | negative | std with no lambda |
| n/a | fails | | std fails only where its lambda does |
| [recipes-spot-an-unsteady-sensor](recipes-spot-an-unsteady-sensor.kav) | recipes | positive | a sensor that spreads too much |
| [recipes-steadiest-bowler](recipes-steadiest-bowler.kav) | recipes | positive | the bowler whose runs per over vary least |
| [recipes-flag-outliers](recipes-flag-outliers.kav) | recipes | positive | readings far from the mean flagged |
| n/a | stages | | the spec checks none of its values while compiling (1.8 covers operators, indexes and `unwrap`, not this method), so a literal list and one worked out while running give the same result in every stage; an empty or too short literal list gives `none` while running, not a compile error |
| [conformance: var-and-std-divide-by-count-minus-one](../../../conformance/14-standard-library/var-and-std-divide-by-count-minus-one.kav) | basic | positive | sample and population forms |
| [conformance: describe-gives-a-summary](../../../conformance/14-standard-library/describe-gives-a-summary.kav) | edges | positive | `std` of one value is none |
