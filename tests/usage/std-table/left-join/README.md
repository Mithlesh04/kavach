# std.table.Table.left_join

`t.left_join(other, key, other_key, row)`: as `inner_join`, and `row(a, none)` for a row that matches nothing. Spec [14.34](../../../../docs/spec/14-standard-library/34-table.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it is covered in every category, as a stable item is, and its cases are rewritten when it changes ([format.md](../../format.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-an-unknown-user](basic-an-unknown-user.kav) | basic | positive | every row, matched or not |
| [forms.cases.toml](../forms.cases.toml) | forms | positive, 1 row | the row `left-join`: each way to write it gives the same result |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs.cases.toml](../inputs.cases.toml) | inputs | positive, 1 row | the row `left-join`: on a table worked out by an expression |
| [types.cases.toml](../types.cases.toml) | types | positive, 1 row | the row `left-join`: on a table of other cell types (Known-bug) |
| [nest.cases.toml](../nest.cases.toml) | nest | positive, 1 row | the row `left-join`: inside another expression |
| [chain.cases.toml](../chain.cases.toml) | chain | positive, 1 row | the row `left-join`: its result feeds the next call |
| [places-in-a-task.cases.toml](../places-in-a-task.cases.toml) | places | positive, 1 row | the row `left-join`: in a spawned task, waited for |
| [places-module-constant.cases.toml](../places-module-constant.cases.toml) | places | positive, 1 row | the row `left-join`: on a table kept in a module constant |
| [mix-filtered-in-a-loop.cases.toml](../mix-filtered-in-a-loop.cases.toml) | mix | positive, 1 row | the row `left-join`: on the rows a `filter` kept in a `for` loop, an `if` for none |
| [edges.cases.toml](../edges.cases.toml) | edges | positive, 1 row | the row `left-join-empty-other`: at an edge: no rows, one row, the ends, ten and eleven rows printed |
| [misuse.cases.toml](../misuse.cases.toml) | misuse | negative, 1 row | the row `left-join`: refused when compiling, with its fix |
| n/a | fails | | it never fails while running: it gives a value for every table (14.34, 14.2) |
| [recipes-orders-with-customer-names](../inner-join/recipes-orders-with-customer-names.kav) | recipes | positive | orders joined to customers' names, read by row and column |
| n/a | stages | | the spec checks none of its values while compiling, only a column's name (14.34, in misuse.cases.toml): values known while compiling and worked out while running give the same result at every stage |
