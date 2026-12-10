# std.table.Table.slice

`t[a:b:step]`: a table of those rows, as a list is sliced. Spec [14.34](../../../../docs/spec/14-standard-library/34-table.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it is covered in every category, as a stable item is, and its cases are rewritten when it changes ([format.md](../../format.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-all-but-the-first](basic-all-but-the-first.kav) | basic | positive | a table of some rows |
| [forms.cases.toml](../forms.cases.toml) | forms | positive, 1 row | the row `slice`: each way to write it gives the same result |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs.cases.toml](../inputs.cases.toml) | inputs | positive, 1 row | the row `slice`: on a table worked out by an expression |
| [types.cases.toml](../types.cases.toml) | types | positive, 1 row | the row `slice`: on a table of other cell types |
| [nest.cases.toml](../nest.cases.toml) | nest | positive, 1 row | the row `slice`: inside another expression |
| [chain.cases.toml](../chain.cases.toml) | chain | positive, 1 row | the row `slice`: its result feeds the next call |
| [places-in-a-task.cases.toml](../places-in-a-task.cases.toml) | places | positive, 1 row | the row `slice`: in a spawned task, waited for |
| [places-module-constant.cases.toml](../places-module-constant.cases.toml) | places | positive, 1 row | the row `slice`: on a table kept in a module constant |
| [mix-filtered-in-a-loop.cases.toml](../mix-filtered-in-a-loop.cases.toml) | mix | positive, 1 row | the row `slice`: on the rows a `filter` kept in a `for` loop, an `if` for none |
| [edges.cases.toml](../edges.cases.toml) | edges | positive, 2 rows | the rows `slice-from-the-end`, `slice-backwards`: at an edge: no rows, one row, the ends, ten and eleven rows printed |
| [misuse.cases.toml](../misuse.cases.toml) | misuse | negative, 1 row | the row `slice`: refused when compiling, with its fix |
| [fails-panics.cases.toml](../fails-panics.cases.toml) | fails | failure, 1 row | the row `slice`: a value worked out while running makes it panic |
| [recipes-orders-with-customer-names](../inner-join/recipes-orders-with-customer-names.kav) | recipes | positive | orders joined to customers' names, read by row and column |
| n/a | stages | | the spec checks none of its values while compiling, only a column's name (14.34, in misuse.cases.toml): values known while compiling and worked out while running give the same result at every stage |
