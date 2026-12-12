# std.table.Table.pivot

`t.pivot(row_key, column_key, cell) -> {R: {C: V}}`: `cell` of the table of rows with both keys. Spec [14.34](../../../../docs/spec/14-standard-library/34-table.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it has `basic` cases only. The other categories wait until `std.table` is stable.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-region-by-month](basic-region-by-month.kav) | basic | positive | cells by two keys |
| n/a | forms, layout, inputs, types, nest, chain, places, mix, edges, misuse, fails, recipes, stages | | `std.table` is experimental (spec 12.8): basic cases only until it is stable |
