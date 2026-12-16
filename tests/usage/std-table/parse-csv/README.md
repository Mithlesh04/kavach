# std.table.parse_csv

`table.parse_csv<R>(text) -> Table<R> ! CsvError`: the rows of CSV text, read by RFC 4180. Spec [14.34](../../../../docs/spec/14-standard-library/34-table.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it is covered in every category, as a stable item is, and its cases are rewritten when it changes ([format.md](../../format.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-two-rows](basic-two-rows.kav) | basic | positive | a table from CSV text |
| [forms.cases.toml](../forms.cases.toml) | forms | positive, 1 row | the row `parse-csv`: each way to write it gives the same result |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs.cases.toml](../inputs.cases.toml) | inputs | positive, 1 row | the row `parse-csv`: on a table worked out by an expression |
| [types.cases.toml](../types.cases.toml) | types | positive, 1 row | the row `parse-csv`: on a table of other cell types |
| [nest.cases.toml](../nest.cases.toml) | nest | positive, 1 row | the row `parse-csv`: inside another expression |
| [chain.cases.toml](../chain.cases.toml) | chain | positive, 1 row | the row `parse-csv`: its result feeds the next call |
| [places-in-a-task.cases.toml](../places-in-a-task.cases.toml) | places | positive, 1 row | the row `parse-csv`: in a spawned task, waited for |
| [places-module-constant.cases.toml](../places-module-constant.cases.toml) | places | positive, 1 row | the row `parse-csv`: on a table kept in a module constant |
| [mix-filtered-in-a-loop.cases.toml](../mix-filtered-in-a-loop.cases.toml) | mix | positive, 1 row | the row `parse-csv`: on the rows a `filter` kept in a `for` loop, an `if` for none |
| [edges.cases.toml](../edges.cases.toml) | edges | positive, 4 rows | the rows `parse-csv-header-only`, `parse-csv-crlf-endings`, `parse-csv-columns-in-another-order`, `parse-csv-quoted-separator`: at an edge: no rows, one row, the ends, ten and eleven rows printed |
| [edges-json-names.cases.toml](edges-json-names.cases.toml) | edges | positive, 2 rows | fields with JSON names: a column left out takes the default, the field's own name is unknown |
| [misuse.cases.toml](../misuse.cases.toml) | misuse | negative, 1 row | the row `parse-csv`: refused when compiling, with its fix |
| [fails-csv-errors.cases.toml](../fails-csv-errors.cases.toml) | fails | positive, 6 rows | the rows `syntax-more-cells`, `missing-column`, `unknown-column`, `value-not-a-number`, `value-empty-cell`, `quote-left-open`: CSV text that doesn't fit gives each `CsvError` |
| [recipes-monthly-totals-from-a-report](recipes-monthly-totals-from-a-report.kav) | recipes | positive | a CSV report read, summed by month, pivoted and printed |
| n/a | stages | | the spec checks none of its values while compiling, only a column's name (14.34, in misuse.cases.toml): values known while compiling and worked out while running give the same result at every stage |
