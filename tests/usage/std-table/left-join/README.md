# std.table.Table.left_join

`t.left_join(other, key, other_key, row)`: as `inner_join`, and `row(a, none)` for a row that matches nothing. Spec [14.34](../../../../docs/spec/14-standard-library/34-table.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it has `basic` cases only. The other categories wait until `std.table` is stable.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-an-unknown-user](basic-an-unknown-user.kav) | basic | positive | every row, matched or not |
| n/a | forms, layout, inputs, types, nest, chain, places, mix, edges, misuse, fails, recipes, stages | | `std.table` is experimental (spec 12.8): basic cases only until it is stable |
