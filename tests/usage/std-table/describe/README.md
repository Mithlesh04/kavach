# std.table.Table.describe

`t.describe() -> {String: Summary}`: with no lambda, the summary (14.2) of each number column, in column order; an optional column is left out. Spec [14.34](../../../../docs/spec/14-standard-library/34-table.md), [14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it has `basic` cases only. The other categories wait until `std.table` is stable.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-two-number-columns](basic-two-number-columns.kav) | basic | positive | a summary of each number column |
| n/a | forms, layout, inputs, types, nest, chain, places, mix, edges, misuse, fails, recipes, stages | | `std.table` is experimental (spec 12.8): basic cases only until it is stable |
