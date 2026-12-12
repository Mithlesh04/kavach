# std.table.Table.print

`print(t)`: the column names, then the rows, numbers to the right and text to the left, then its size. Spec [14.34](../../../../docs/spec/14-standard-library/34-table.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it has `basic` cases only. The other categories wait until `std.table` is stable.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-two-columns](basic-two-columns.kav) | basic | positive | a table printed as a grid |
| n/a | forms, layout, inputs, types, nest, chain, places, mix, edges, misuse, fails, recipes, stages | | `std.table` is experimental (spec 12.8): basic cases only until it is stable |
