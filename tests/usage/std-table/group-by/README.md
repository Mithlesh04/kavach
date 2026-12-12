# std.table.Table.group_by

`t.group_by(key) -> {K: Table<R>}`: a table for each key, in the order first seen. Spec [14.34](../../../../docs/spec/14-standard-library/34-table.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it has `basic` cases only. The other categories wait until `std.table` is stable.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-rows-per-region](basic-rows-per-region.kav) | basic | positive | tables by key |
| [basic-sum-per-region](basic-sum-per-region.kav) | basic | positive | the sum of a column for each key |
| n/a | forms, layout, inputs, types, nest, chain, places, mix, edges, misuse, fails, recipes, stages | | `std.table` is experimental (spec 12.8): basic cases only until it is stable |
