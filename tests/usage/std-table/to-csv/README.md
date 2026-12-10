# std.table.Table.to_csv

`t.to_csv() -> String`: a line of column names, then one line for each row, each ending with a line break. Spec [14.34](../../../../docs/spec/14-standard-library/34-table.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it is covered in every category, as a stable item is, and its cases are rewritten when it changes ([format.md](../../format.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-three-sales](basic-three-sales.kav) | basic | positive | a table as CSV text |
| [forms.cases.toml](../forms.cases.toml) | forms | positive, 1 row | the row `to-csv`: each way to write it gives the same result |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs.cases.toml](../inputs.cases.toml) | inputs | positive, 1 row | the row `to-csv`: on a table worked out by an expression |
| [types.cases.toml](../types.cases.toml) | types | positive, 1 row | the row `to-csv`: on a table of other cell types |
| [nest.cases.toml](../nest.cases.toml) | nest | positive, 1 row | the row `to-csv`: inside another expression |
| [chain.cases.toml](../chain.cases.toml) | chain | positive, 1 row | the row `to-csv`: its result feeds the next call |
| [places-in-a-task.cases.toml](../places-in-a-task.cases.toml) | places | positive, 1 row | the row `to-csv`: in a spawned task, waited for |
| [places-module-constant.cases.toml](../places-module-constant.cases.toml) | places | positive, 1 row | the row `to-csv`: on a table kept in a module constant |
| [mix-filtered-in-a-loop.cases.toml](../mix-filtered-in-a-loop.cases.toml) | mix | positive, 1 row | the row `to-csv`: on the rows a `filter` kept in a `for` loop, an `if` for none |
| [edges.cases.toml](../edges.cases.toml) | edges | positive, 2 rows | the rows `to-csv-quotes-a-separator`, `to-csv-no-rows`: at an edge: no rows, one row, the ends, ten and eleven rows printed |
| [misuse.cases.toml](../misuse.cases.toml) | misuse | negative, 1 row | the row `to-csv`: refused when compiling, with its fix |
| n/a | fails | | it never fails: every cell has a text form (14.34) |
| [recipes-clean-a-file-and-save-it](../read-csv/recipes-clean-a-file-and-save-it.kav) | recipes | positive | a raw file cleaned, sorted and saved |
| n/a | stages | | the spec checks none of its values while compiling, only a column's name (14.34, in misuse.cases.toml): values known while compiling and worked out while running give the same result at every stage |
