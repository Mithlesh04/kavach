# std.table.Table.group_by

`t.group_by(key) -> {K: Table<R>}`: a table for each key, in the order first seen. Spec [14.34](../../../../docs/spec/14-standard-library/34-table.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it is covered in every category, as a stable item is, and its cases are rewritten when it changes ([format.md](../../format.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-rows-per-region](basic-rows-per-region.kav) | basic | positive | tables by key |
| [basic-sum-per-region](basic-sum-per-region.kav) | basic | positive | the sum of a column for each key |
| [forms.cases.toml](../forms.cases.toml) | forms | positive, 1 row | the row `group-by`: each way to write it gives the same result |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs.cases.toml](../inputs.cases.toml) | inputs | positive, 1 row | the row `group-by`: on a table worked out by an expression |
| [types.cases.toml](../types.cases.toml) | types | positive, 1 row | the row `group-by`: on a table of other cell types |
| [nest.cases.toml](../nest.cases.toml) | nest | positive, 1 row | the row `group-by`: inside another expression |
| [chain.cases.toml](../chain.cases.toml) | chain | positive, 1 row | the row `group-by`: its result feeds the next call |
| [places-in-a-task.cases.toml](../places-in-a-task.cases.toml) | places | positive, 1 row | the row `group-by`: in a spawned task, waited for |
| [places-module-constant.cases.toml](../places-module-constant.cases.toml) | places | positive, 1 row | the row `group-by`: on a table kept in a module constant |
| [mix-filtered-in-a-loop.cases.toml](../mix-filtered-in-a-loop.cases.toml) | mix | positive, 1 row | the row `group-by`: on the rows a `filter` kept in a `for` loop, an `if` for none |
| [edges.cases.toml](../edges.cases.toml) | edges | positive, 1 row | the row `group-by-one-key`: at an edge: no rows, one row, the ends, ten and eleven rows printed |
| [misuse.cases.toml](../misuse.cases.toml) | misuse | negative, 1 row | the row `group-by`: refused when compiling, with its fix |
| [fails-panics.cases.toml](../fails-panics.cases.toml) | fails | failure, 1 row | the row `group-by`: a value worked out while running makes it panic |
| [recipes-monthly-totals-from-a-report](../parse-csv/recipes-monthly-totals-from-a-report.kav) | recipes | positive | a CSV report read, summed by month, pivoted and printed |
| n/a | stages | | the spec checks none of its values while compiling, only a column's name (14.34, in misuse.cases.toml): values known while compiling and worked out while running give the same result at every stage |
