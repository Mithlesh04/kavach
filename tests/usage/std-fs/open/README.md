# std.fs.open

`fs.open(path) -> FileReader ! FsError` opens a file to read any part of it, in any order: `read_at(offset, n, from_end: false)` gives a slice of the file as it is now, clamped as a slice is, and `size()` its size. It needs `Fs.read` ([spec 14.3, Reading at any offset](../../../../docs/spec/14-standard-library/03-fs.md#reading-at-any-offset)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-size-of-an-open-file](basic-size-of-an-open-file.kav) | basic | positive | an open file's size |
| [forms-named-arguments.cases.toml](../forms-named-arguments.cases.toml) | forms | positive, 1 row | every argument by name: row `open` |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 5 rows | offsets as a literal, a variable, an expression, from the end, past the end |
| n/a | types | | it takes paths and plain values of fixed types; it has no type parameter |
| [nest-reader-passed-on](nest-reader-passed-on.kav) | nest | positive | the reader passed straight into a function |
| [chain-last-bytes-as-text](chain-last-bytes-as-text.kav) | chain | positive | open, read the end, text, capitals |
| [places-in-a-helper.cases.toml](../places-in-a-helper.cases.toml) | places | positive, 1 row | in a helper that passes its error on with `try`: row `open` |
| [mix-in-a-for-loop.cases.toml](../mix-in-a-for-loop.cases.toml) | mix | positive, 1 row | for each of two files, in a `for` loop: row `open` |
| [mix-while-reads-in-blocks](mix-while-reads-in-blocks.kav) | mix | positive | a `while` loop of `read_at` that breaks on empty bytes |
| [mix-catch-each-error.cases.toml](../mix-catch-each-error.cases.toml) | mix | positive, 1 row | in a helper with `try`, caught in `main`, the `FsError` variant named in a `match` arm with a guard: row `open-missing` |
| [mix-in-a-spawned-task.cases.toml](../mix-in-a-spawned-task.cases.toml) | mix | positive, 1 row | in a spawned task, printed after `.wait()`: row `open` |
| [mix-in-a-test-block.cases.toml](../mix-in-a-test-block.cases.toml) | mix | positive, 1 row | in a `test` block with `Fs = fake`, after a loop of writes: row `open-each` |
| [mix-results-in-a-record.cases.toml](../mix-results-in-a-record.cases.toml) | mix | positive, 1 row | kept in a record's field, inside a list, printed whole and in a template: row `open` |
| [edges-empty-file](edges-empty-file.kav) | edges | positive | an empty file: size 0, empty reads |
| [conformance: fs-read-at-reads-any-part](../../../conformance/14-standard-library/fs-read-at-reads-any-part.kav) | edges | positive | reads in any order, clamped |
| [conformance: fs-read-at-sees-a-shorter-file](../../../conformance/14-standard-library/fs-read-at-sees-a-shorter-file.kav) | edges | positive | a file made shorter gives fewer bytes |
| [misuse-text-offset](misuse-text-offset.kav) | misuse | negative | an offset given as text |
| [conformance: fs-open-needs-fs-read](../../../conformance/14-standard-library/fs-open-needs-fs-read.kav) | misuse | negative | it needs `Fs.read` |
| [conformance: fs-open-of-a-missing-file-or-folder-fails](../../../conformance/14-standard-library/fs-open-of-a-missing-file-or-folder-fails.kav) | fails | failure | `NotFound` and `IsFolder` |
| [conformance: fs-open-stays-inside-its-folder](../../../conformance/14-standard-library/fs-open-stays-inside-its-folder.kav) | fails | failure | outside `uses Fs("…")` it is `Denied` |
| [recipes-find-a-record-through-the-footer](recipes-find-a-record-through-the-footer.kav) | recipes | positive | a footer read from the end points at the index |
| [recipes-last-line-of-a-log](recipes-last-line-of-a-log.kav) | recipes | positive | the last line from the last 16 bytes; a short log read whole |
| [recipes-follow-a-growing-log](recipes-follow-a-growing-log.kav) | recipes | positive | only the lines added since the last size are read |
| [stages-wrong-half.cases.toml](../stages-wrong-half.cases.toml), row `std.fs.open` | stages | negative | a function that lists only `Fs.write` is refused at check |
| [stages-outside-folder.cases.toml](../stages-outside-folder.cases.toml), row `std.fs.open` | stages | failure | inside `uses Fs(folder)` a constant path outside compiles, and is `Denied` only when it runs |
| [stages-fake-disk.cases.toml](../stages-fake-disk.cases.toml), row `std.fs.open` | stages | positive | under `kavach test` with `Fs = fake`, on a disk in memory |
