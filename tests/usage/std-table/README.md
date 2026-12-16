# std-table

Usage cases for `std.table`: tables of records kept as columns, with the methods of a list. Spec [14.34](../../../docs/spec/14-standard-library/34-table.md).

`std.table` is experimental (spec 12.8, decision 0190), and covered in every category as a stable module is ([format.md](../format.md)); its cases are rewritten when it changes. Many more of its rules, CSV's above all, are in the conformance tests (`tests/conformance/14-standard-library/table-*.kav`, `csv-*.kav`).

| Folder | Item | About |
|---|---|---|
| [of](of/README.md) | `std.table.of` | a table of a list |
| [parse-csv](parse-csv/README.md) | `std.table.parse_csv` | a table from CSV text |
| [to-csv](to-csv/README.md) | `std.table.Table.to_csv` | a table as CSV text |
| [write-csv](write-csv/README.md) | `std.table.Table.write_csv` | a table written to a file |
| [read-csv](read-csv/README.md) | `std.table.read_csv` | a table read from a file |
| [len](len/README.md) | `std.table.Table.len` | how many rows |
| [columns](columns/README.md) | `std.table.Table.columns` | the column names |
| [index](index/README.md) | `std.table.Table.index` | one row by its place |
| [get](get/README.md) | `std.table.Table.get` | a row or none |
| [slice](slice/README.md) | `std.table.Table.slice` | a table of some rows |
| [column](column/README.md) | `std.table.Table.column` | a column as a list |
| [rows](rows/README.md) | `std.table.Table.rows` | every row as a list |
| [filter](filter/README.md) | `std.table.Table.filter` | a table of the rows that pass |
| [map](map/README.md) | `std.table.Table.map` | a new table or a list |
| [sort-by](sort-by/README.md) | `std.table.Table.sort_by` | rows sorted by a key |
| [group-by](group-by/README.md) | `std.table.Table.group_by` | tables by key |
| [inner-join](inner-join/README.md) | `std.table.Table.inner_join` | matching rows joined |
| [left-join](left-join/README.md) | `std.table.Table.left_join` | every row, matched or not |
| [pivot](pivot/README.md) | `std.table.Table.pivot` | cells by two keys |
| [print](print/README.md) | `std.table.Table.print` | a table printed as a grid |
| [describe](describe/README.md) | `std.table.Table.describe` | a summary of each number column |
| [fold](fold/README.md) | `std.table.Table.fold` | one value from all the rows |


## Tables across the items

Each row of these tables is a case of the item its `func` column names.

| Item or file | Category or dimension | Cases | About |
|---|---|---|---|
| [chain-csv-files.cases.toml](chain-csv-files.cases.toml) | chain | positive, 2 rows | in a chain, on a fake disk |
| [chain.cases.toml](chain.cases.toml) | chain | positive, 19 rows | its result feeds the next call |
| [edges-csv-files.cases.toml](edges-csv-files.cases.toml) | edges | positive, 2 rows | a header only, no rows, a file written twice, on a fake disk |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 26 rows | at an edge: no rows, one row, the ends, ten and eleven rows printed |
| [fails-csv-errors.cases.toml](fails-csv-errors.cases.toml) | fails | positive, 6 rows | CSV text that doesn't fit gives each `CsvError` |
| [fails-csv-files.cases.toml](fails-csv-files.cases.toml) | fails | positive, 2 rows | a missing file and a bad cell, on a fake disk |
| [fails-panics.cases.toml](fails-panics.cases.toml) | fails | failure, 5 rows | a value worked out while running makes it panic |
| [forms-csv-files.cases.toml](forms-csv-files.cases.toml) | forms | positive, 2 rows | `sep:` and `unknown:`, on a fake disk |
| [forms.cases.toml](forms.cases.toml) | forms | positive, 12 rows | each way to write it gives the same result |
| [inputs-csv-files.cases.toml](inputs-csv-files.cases.toml) | inputs | positive, 2 rows | a path and a table worked out by expressions, on a fake disk |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 19 rows | on a table worked out by an expression |
| [misuse-csv-files-need-fs.cases.toml](misuse-csv-files-need-fs.cases.toml) | misuse | negative, 2 rows | a `pub` function without `uses Fs`, refused |
| [misuse-field-types.cases.toml](misuse-field-types.cases.toml) | misuse | negative, 2 rows | a field type a cell can't hold, refused |
| [misuse.cases.toml](misuse.cases.toml) | misuse | negative, 19 rows | refused when compiling, with its fix |
| [mix-csv-files.cases.toml](mix-csv-files.cases.toml) | mix | positive, 2 rows | in a `for` loop, with `catch`, on a fake disk |
| [mix-filtered-in-a-loop.cases.toml](mix-filtered-in-a-loop.cases.toml) | mix | positive, 19 rows | on the rows a `filter` kept in a `for` loop, an `if` for none |
| [nest-csv-files.cases.toml](nest-csv-files.cases.toml) | nest | positive, 2 rows | inside another expression, on a fake disk |
| [nest.cases.toml](nest.cases.toml) | nest | positive, 19 rows | inside another expression |
| [places-in-a-task.cases.toml](places-in-a-task.cases.toml) | places | positive, 19 rows | in a spawned task, waited for |
| [places-module-constant.cases.toml](places-module-constant.cases.toml) | places | positive, 19 rows | on a table kept in a module constant |
| [types-csv-files.cases.toml](types-csv-files.cases.toml) | types | positive, 2 rows | a declared and an anonymous row type, on a fake disk |
| [types.cases.toml](types.cases.toml) | types | positive, 19 rows | on a table of other cell types (`left-join`: Known-bug) |
## Not covered yet

- `count_by`, `unique`, `unique_by`, `min_by`, `max_by`, `mean`, `median`, `var`, `std`, `any`, `all`, `count`, `sum`, `find` and `for_each` on a table: they are a list's methods (14.2) with a list's results.
- Tables on the GPU: not built yet.
