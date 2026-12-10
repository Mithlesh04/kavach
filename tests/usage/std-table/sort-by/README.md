# std.table.Table.sort_by

`t.sort_by(key) -> Table<R>`: a table sorted by `key`, equal keys keeping their order. Spec [14.34](../../../../docs/spec/14-standard-library/34-table.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it is covered in every category, as a stable item is, and its cases are rewritten when it changes ([format.md](../../format.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-by-amount](basic-by-amount.kav) | basic | positive | rows sorted by a key |
| [forms.cases.toml](../forms.cases.toml) | forms | positive, 1 row | the row `sort-by`: each way to write it gives the same result |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs.cases.toml](../inputs.cases.toml) | inputs | positive, 1 row | the row `sort-by`: on a table worked out by an expression |
| [types.cases.toml](../types.cases.toml) | types | positive, 1 row | the row `sort-by`: on a table of other cell types |
| [nest.cases.toml](../nest.cases.toml) | nest | positive, 1 row | the row `sort-by`: inside another expression |
| [chain.cases.toml](../chain.cases.toml) | chain | positive, 1 row | the row `sort-by`: its result feeds the next call |
| [places-in-a-task.cases.toml](../places-in-a-task.cases.toml) | places | positive, 1 row | the row `sort-by`: in a spawned task, waited for |
| [places-module-constant.cases.toml](../places-module-constant.cases.toml) | places | positive, 1 row | the row `sort-by`: on a table kept in a module constant |
| [mix-filtered-in-a-loop.cases.toml](../mix-filtered-in-a-loop.cases.toml) | mix | positive, 1 row | the row `sort-by`: on the rows a `filter` kept in a `for` loop, an `if` for none |
| [edges.cases.toml](../edges.cases.toml) | edges | positive, 1 row | the row `sort-by-ties-keep-order`: at an edge: no rows, one row, the ends, ten and eleven rows printed |
| [misuse.cases.toml](../misuse.cases.toml) | misuse | negative, 1 row | the row `sort-by`: refused when compiling, with its fix |
| n/a | fails | | it never fails while running: it gives a value for every table (14.34, 14.2) |
| [recipes-monthly-totals-from-a-report](../parse-csv/recipes-monthly-totals-from-a-report.kav) | recipes | positive | a CSV report read, summed by month, pivoted and printed |
| [recipes-clean-a-file-and-save-it](../read-csv/recipes-clean-a-file-and-save-it.kav) | recipes | positive | a raw file cleaned, sorted and saved |
| n/a | stages | | the spec checks none of its values while compiling, only a column's name (14.34, in misuse.cases.toml): values known while compiling and worked out while running give the same result at every stage |
