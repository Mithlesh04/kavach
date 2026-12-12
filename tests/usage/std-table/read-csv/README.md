# std.table.read_csv

`table.read_csv<R>(path) -> Table<R> ! CsvError`: the rows of a CSV file, read as the file is read; needs `Fs`. Spec [14.34](../../../../docs/spec/14-standard-library/34-table.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it has `basic` cases only. The other categories wait until `std.table` is stable.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-file-on-the-fake-disk](basic-a-file-on-the-fake-disk.kav) | basic | positive | a table read from a file |
| n/a | forms, layout, inputs, types, nest, chain, places, mix, edges, misuse, fails, recipes, stages | | `std.table` is experimental (spec 12.8): basic cases only until it is stable |
