# std.table.read_csv

`table.read_csv<R>(path) -> Table<R> ! CsvError`: the rows of a CSV file, read as the file is read; needs `Fs`. Spec [14.34](../../../../docs/spec/14-standard-library/34-table.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it is covered in every category, as a stable item is, and its cases are rewritten when it changes ([format.md](../../format.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-file-on-the-fake-disk](basic-a-file-on-the-fake-disk.kav) | basic | positive | a table read from a file |
| [forms-csv-files.cases.toml](../forms-csv-files.cases.toml) | forms | positive, 1 row | the row `read-csv`: `sep:` and `unknown:`, on a fake disk |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs-csv-files.cases.toml](../inputs-csv-files.cases.toml) | inputs | positive, 1 row | the row `read-csv`: a path and a table worked out by expressions, on a fake disk |
| [types-csv-files.cases.toml](../types-csv-files.cases.toml) | types | positive, 1 row | the row `read-csv`: a declared and an anonymous row type, on a fake disk |
| [nest-csv-files.cases.toml](../nest-csv-files.cases.toml) | nest | positive, 1 row | the row `read-csv`: inside another expression, on a fake disk |
| [chain-csv-files.cases.toml](../chain-csv-files.cases.toml) | chain | positive, 1 row | the row `read-csv`: in a chain, on a fake disk |
| n/a | places | | it needs `Fs` (8.1): every case runs it in a `test` block on a fake disk, as the basic case does; a function that uses it is in misuse-csv-files-need-fs.cases.toml |
| [mix-csv-files.cases.toml](../mix-csv-files.cases.toml) | mix | positive, 1 row | the row `read-csv`: in a `for` loop, with `catch`, on a fake disk |
| [edges-csv-files.cases.toml](../edges-csv-files.cases.toml) | edges | positive, 1 row | the row `read-csv`: a header only, no rows, a file written twice, on a fake disk |
| [misuse-csv-files-need-fs.cases.toml](../misuse-csv-files-need-fs.cases.toml) | misuse | negative, 1 row | the row `read-csv`: a `pub` function without `uses Fs`, refused |
| [fails-csv-files.cases.toml](../fails-csv-files.cases.toml) | fails | positive, 2 rows | the rows `read-csv-missing-file`, `read-csv-bad-cell`: a missing file and a bad cell, on a fake disk |
| [recipes-clean-a-file-and-save-it](recipes-clean-a-file-and-save-it.kav) | recipes | positive | a raw file cleaned, sorted and saved |
| n/a | stages | | it needs `Fs`, so a case runs it only under `kavach test` on a fake disk (11.5); a `pub` function without `uses Fs` is refused at `check` (misuse-csv-files-need-fs.cases.toml) |
