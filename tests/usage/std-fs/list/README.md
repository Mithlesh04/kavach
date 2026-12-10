# std.fs.list

`fs.list(folder) -> [String] ! FsError` gives the names in a folder, files and folders alike, sorted. It needs `Fs.read` ([spec 14.3](../../../../docs/spec/14-standard-library/03-fs.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-list-saved-games](basic-list-saved-games.kav) | basic | positive | names come sorted |
| [forms-named-arguments.cases.toml](../forms-named-arguments.cases.toml) | forms | positive, 1 row | every argument by name: row `list` |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 4 rows | the folder as a literal, a variable, an expression and a call's result |
| n/a | types | | it takes paths and plain values of fixed types; it has no type parameter |
| [nest-how-many-files](nest-how-many-files.kav) | nest | positive | the list used inside a comparison |
| [chain-filter-and-join](chain-filter-and-join.kav) | chain | positive | names filtered and joined |
| [places-in-a-helper.cases.toml](../places-in-a-helper.cases.toml) | places | positive, 1 row | in a helper that passes its error on with `try`: row `list` |
| [mix-in-a-for-loop.cases.toml](../mix-in-a-for-loop.cases.toml) | mix | positive, 1 row | for each of two files, in a `for` loop: row `list` |
| [mix-records-from-a-folder](mix-records-from-a-folder.kav) | mix | positive | a `for` loop over the names with `continue`, building and sorting records |
| [mix-count-by-extension](mix-count-by-extension.kav) | mix | positive | names counted by extension into a dict, walked with `if` in a `for` loop |
| [mix-in-a-spawned-task.cases.toml](../mix-in-a-spawned-task.cases.toml) | mix | positive, 1 row | in a spawned task, printed after `.wait()`: row `list` |
| [mix-in-a-test-block.cases.toml](../mix-in-a-test-block.cases.toml) | mix | positive, 1 row | in a `test` block with `Fs = fake`, after a loop of writes: row `list` |
| [mix-results-in-a-record.cases.toml](../mix-results-in-a-record.cases.toml) | mix | positive, 1 row | kept in a record's field, inside a list, printed whole and in a template: row `list` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | an empty folder, an empty file, a Unicode name, a name without an ending |
| [conformance: fs-list-gives-sorted-names](../../../conformance/14-standard-library/fs-list-gives-sorted-names.kav) | edges | failure | an empty folder is `[]`; a missing one is `NotFound` |
| [misuse-pub-fn-without-fs-read](misuse-pub-fn-without-fs-read.kav) | misuse | negative | a `pub fn` must list `Fs.read` |
| [conformance: fs-a-folder-is-not-a-file](../../../conformance/14-standard-library/fs-a-folder-is-not-a-file.kav) | fails | failure | listing a file is refused |
| [recipes-size-of-a-folder](recipes-size-of-a-folder.kav) | recipes | positive | the sizes of a folder's files added up |
| [recipes-newest-numbered-report](recipes-newest-numbered-report.kav) | recipes | positive | names sorted as text; the newest report found by its number |
| [recipes-what-each-path-holds](recipes-what-each-path-holds.kav) | recipes | positive | entries, empty, a file instead of a folder, or missing |
| [stages-wrong-half.cases.toml](../stages-wrong-half.cases.toml), row `std.fs.list` | stages | negative | a function that lists only `Fs.write` is refused at check |
| [stages-outside-folder.cases.toml](../stages-outside-folder.cases.toml), row `std.fs.list` | stages | failure | inside `uses Fs(folder)` a constant path outside compiles, and is `Denied` only when it runs |
| [stages-fake-disk.cases.toml](../stages-fake-disk.cases.toml), row `std.fs.list` | stages | positive | under `kavach test` with `Fs = fake`, on a disk in memory |
