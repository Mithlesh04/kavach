# std.table.Table.map

`t.map(f)`: a `Table<S>` when `f` gives a record whose fields a cell can hold; otherwise a list. Spec [14.34](../../../../docs/spec/14-standard-library/34-table.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it has `basic` cases only. The other categories wait until `std.table` is stable.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-add-a-column](basic-add-a-column.kav) | basic | positive | a new table or a list |
| n/a | forms, layout, inputs, types, nest, chain, places, mix, edges, misuse, fails, recipes, stages | | `std.table` is experimental (spec 12.8): basic cases only until it is stable |
