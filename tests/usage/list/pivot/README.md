# list.pivot

`items.pivot(row_key: fn(T) -> R, column_key: fn(T) -> C, cell: fn([T]) -> V) -> {R: {C: V}}` means `group_by(row_key).map_values(g => g.group_by(column_key).map_values(cell))`. Each row's dict holds only the cells that have items, so a missing cell is read with `??` ([14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md#grouping-and-statistics)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-count-per-month](basic-count-per-month.kav) | basic | positive | sales counted per region and month |
| n/a | forms | | it has one form: the method call |
| n/a | layout | | made by the tool from the other cases |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 5 rows | sum, count, largest, list and mean cells |
| n/a | types | | the item types it takes are in edges and in the group's shapes matrix |
| [nest-per-week](nest-per-week.kav) | nest | positive | pivot inside map |
| [chain-columns-per-row](chain-columns-per-row.kav) | chain | positive | pivot, then map_values |
| n/a | places | | a method call is an expression: nest and recipes show it in lambdas, loops and functions |
| [mix-with-features.cases.toml](mix-with-features.cases.toml) | mix | positive, 10 rows | tuples in a `for` loop, `?.` chains and `??`, cells matched with `none`, rows built with `try`, a `Number` bound, a method, a task, an `if` key with a default argument, an example, a test block |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | empty, one, one row, order first seen, Unicode |
| [edges-columns-first-seen](edges-columns-first-seen.kav) | edges | positive | column keys in the order first seen |
| [misuse-no-cell](misuse-no-cell.kav) | misuse | negative | the cell lambda left out |
| n/a | fails | | pivot fails only where its lambdas do |
| [recipes-attendance-table](recipes-attendance-table.kav) | recipes | positive | an attendance table |
| [recipes-sales-by-region-and-quarter](recipes-sales-by-region-and-quarter.kav) | recipes | positive | sales summed per region and quarter |
| [recipes-best-mark-per-subject](recipes-best-mark-per-subject.kav) | recipes | positive | each student's best mark in each subject |
| n/a | stages | | the spec checks none of its values while compiling (1.8 covers operators, indexes and `unwrap`, not this method), so a literal list and one worked out while running give the same result in every stage |
| [conformance: pivot-groups-by-two-keys](../../../conformance/14-standard-library/pivot-groups-by-two-keys.kav) | basic | positive | sums per region and month, a missing cell |
