# std.fs.append_text

`fs.append_text(path, text) ! FsError` adds `text` to the end of a file, creating the file if needed. It needs `Fs.write` ([spec 14.3](../../../../docs/spec/14-standard-library/03-fs.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-keep-a-log](basic-keep-a-log.kav) | basic | positive | entries added one after another |
| [forms-named-arguments.cases.toml](../forms-named-arguments.cases.toml) | forms | positive, 1 row | every argument by name: row `append_text` |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 4 rows | the text as a literal, a variable, an expression and a call's result |
| n/a | types | | it takes paths and plain values of fixed types; it has no type parameter |
| n/a | nest | | it gives no value, so it can't sit inside another expression |
| n/a | chain | | it gives no value to chain on |
| [places-in-a-helper.cases.toml](../places-in-a-helper.cases.toml) | places | positive, 1 row | in a helper that passes its error on with `try`: row `append_text` |
| [mix-in-a-for-loop.cases.toml](../mix-in-a-for-loop.cases.toml) | mix | positive, 1 row | for each of two files, in a `for` loop: row `append_text` |
| [mix-method-of-a-record](mix-method-of-a-record.kav) | mix | positive | a record's method, a module constant and a named argument with a default |
| [mix-catch-each-error.cases.toml](../mix-catch-each-error.cases.toml) | mix | positive, 1 row | in a helper with `try`, caught in `main`, the `FsError` variant named in a `match` arm with a guard: row `append-text-folder` |
| [mix-in-a-spawned-task.cases.toml](../mix-in-a-spawned-task.cases.toml) | mix | positive, 1 row | in a spawned task, printed after `.wait()`: row `append_text` |
| [mix-in-a-test-block.cases.toml](../mix-in-a-test-block.cases.toml) | mix | positive, 1 row | in a `test` block with `Fs = fake`, after a loop of writes: row `append-text-each` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 3 rows | empty text, an empty file, Unicode split in two |
| [conformance: fs-append-creates-a-missing-file](../../../conformance/14-standard-library/fs-append-creates-a-missing-file.kav) | edges | positive | a missing file is created |
| [misuse-only-fs-read](misuse-only-fs-read.kav) | misuse | negative | `Fs.read` doesn't allow appending |
| [fails-on-a-folder](fails-on-a-folder.kav) | fails | failure | a folder is `IsFolder` |
| [recipes-record-orders-in-a-log](recipes-record-orders-in-a-log.kav) | recipes | positive | orders added to a CSV log as they come |
| [recipes-count-visits-by-name](recipes-count-visits-by-name.kav) | recipes | positive | a visitor book: one line per argument, then visits counted per name |
| [recipes-alerts-from-two-checks](recipes-alerts-from-two-checks.kav) | recipes | positive | two disk checks add their alerts to one log, shown whole |
| [stages-wrong-half.cases.toml](../stages-wrong-half.cases.toml), row `std.fs.append_text` | stages | negative | a function that lists only `Fs.read` is refused at check |
| [stages-outside-folder.cases.toml](../stages-outside-folder.cases.toml), row `std.fs.append_text` | stages | failure | inside `uses Fs(folder)` a constant path outside compiles, and is `Denied` only when it runs |
| [stages-fake-disk.cases.toml](../stages-fake-disk.cases.toml), row `std.fs.append_text` | stages | positive | under `kavach test` with `Fs = fake`, on a disk in memory |
