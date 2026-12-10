# list.var

`items.var(f: fn(T) -> N, correction: Int = 1) -> Float?` gives the variance of `f(item)`: the squared differences from the mean, added exactly, divided by the count minus `correction`. The default 1 is the sample form; `correction: 0` is the population form. It is `none` when the count is not above `correction` ([14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md#grouping-and-statistics)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-two-readings](basic-two-readings.kav) | basic | positive | the variance of two readings |
| n/a | forms | | it has one form: the method call |
| n/a | layout | | made by the tool from the other cases |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 5 rows | default, `correction: 0` and `2`, scaled, Float |
| n/a | types | | the item types it takes are in edges and in the group's shapes matrix |
| [nest-per-group](nest-per-group.kav) | nest | positive | var inside map |
| [chain-after-filter](chain-after-filter.kav) | chain | positive | filter, then var |
| n/a | places | | a method call is an expression: nest and recipes show it in lambdas, loops and functions |
| [mix-with-features.cases.toml](mix-with-features.cases.toml) | mix | positive, 11 rows | a `.field` key with `if let`, a `match` on `none` with a guard, the correction from a default argument, dict values in a template, an error function with `try`, a `Number` bound, tasks, a `while` condition, an example, a test block with `near`, frozen tuples |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 7 rows | empty, one, count not above the correction, equal, floats, Int8 limits |
| [misuse-ddof](misuse-ddof.kav) | misuse | negative | NumPy's `ddof:` |
| n/a | fails | | var fails only where its lambda does |
| [recipes-steadier-machine](recipes-steadier-machine.kav) | recipes | positive | the steadier of two machines |
| [recipes-safer-fund](recipes-safer-fund.kav) | recipes | positive | the fund whose returns vary least |
| [recipes-check-a-scale](recipes-check-a-scale.kav) | recipes | positive | a scale is calibrated when its weighings vary little |
| n/a | stages | | the spec checks none of its values while compiling (1.8 covers operators, indexes and `unwrap`, not this method), so a literal list and one worked out while running give the same result in every stage; an empty or too short literal list gives `none` while running, not a compile error |
| [conformance: var-and-std-divide-by-count-minus-one](../../../conformance/14-standard-library/var-and-std-divide-by-count-minus-one.kav) | basic | positive | sample and population forms |
