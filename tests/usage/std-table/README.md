# std-table

Usage cases for `std.table`: tables of records kept as columns, with the methods of a list. Spec [14.34](../../../docs/spec/14-standard-library/34-table.md).

`std.table` is experimental (spec 12.8, decision 0190), so each item has a `basic` case only; the other categories wait until it is stable. Many more of its rules, CSV's above all, are in the conformance tests (`tests/conformance/14-standard-library/table-*.kav`, `csv-*.kav`).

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

## Not covered yet

- `count_by`, `unique`, `unique_by`, `min_by`, `max_by`, `mean`, `median`, `var`, `std`, `any`, `all`, `count`, `sum`, `find` and `for_each` on a table: they are a list's methods (14.2) with a list's results.
- Tables on the GPU: not built yet.
