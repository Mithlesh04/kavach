# std.fs.remove

`fs.remove(path) ! FsError` deletes a file or an empty folder; a folder that still holds something is `NotEmpty` (`fs.remove_all` removes it all). It needs `Fs.write` ([spec 14.3](../../../../docs/spec/14-standard-library/03-fs.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-delete-a-temp-file](basic-delete-a-temp-file.kav) | basic | positive | a file deleted |
| [forms-named-arguments.cases.toml](../forms-named-arguments.cases.toml) | forms | positive, 1 row | every argument by name: row `remove` |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 4 rows | the path as a literal, a variable, an expression and a call's result |
| n/a | types | | it takes paths and plain values of fixed types; it has no type parameter |
| n/a | nest | | it gives no value, so it can't sit inside another expression |
| n/a | chain | | it gives no value to chain on |
| [places-in-a-helper.cases.toml](../places-in-a-helper.cases.toml) | places | positive, 1 row | in a helper that passes its error on with `try`: row `remove` |
| [mix-in-a-for-loop.cases.toml](../mix-in-a-for-loop.cases.toml) | mix | positive, 1 row | for each of two files, in a `for` loop: row `remove` |
| [mix-skip-missing-in-a-loop](mix-skip-missing-in-a-loop.kav) | mix | positive | `continue` in the `NotFound` arm of a `catch`, `fail` for the rest |
| [mix-catch-each-error.cases.toml](../mix-catch-each-error.cases.toml) | mix | positive, 2 rows | in a helper with `try`, caught in `main`, the `FsError` variant named in a `match` arm with a guard: rows `remove-not-empty`, `remove-missing` |
| [mix-in-a-spawned-task.cases.toml](../mix-in-a-spawned-task.cases.toml) | mix | positive, 1 row | in a spawned task, printed after `.wait()`: row `remove` |
| [mix-in-a-test-block.cases.toml](../mix-in-a-test-block.cases.toml) | mix | positive, 1 row | in a `test` block with `Fs = fake`, after a loop of writes: row `remove-one` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 3 rows | an empty folder, an empty file, a Unicode name |
| [misuse-only-fs-read](misuse-only-fs-read.kav) | misuse | negative | `Fs.read` doesn't allow it |
| [fails-outside-its-folder](fails-outside-its-folder.kav) | fails | failure | outside `uses Fs("…")` it is `Denied` |
| [conformance: fs-remove-refuses-a-folder-with-files](../../../conformance/14-standard-library/fs-remove-refuses-a-folder-with-files.kav) | fails | failure | a folder with files is `NotEmpty` |
| [conformance: fs-missing-paths-are-not-found](../../../conformance/14-standard-library/fs-missing-paths-are-not-found.kav) | fails | failure | a missing path is `NotFound` |
| [recipes-delete-temporary-files](recipes-delete-temporary-files.kav) | recipes | positive | `.tmp` files deleted, the rest kept |
| [recipes-remove-empty-folders](recipes-remove-empty-folders.kav) | recipes | positive | empty folders removed; one that holds a file kept, told by `NotEmpty` |
| [recipes-uninstall-from-a-manifest](recipes-uninstall-from-a-manifest.kav) | recipes | positive | an uninstaller deletes what its manifest lists and counts what is gone |
| [stages-wrong-half.cases.toml](../stages-wrong-half.cases.toml), row `std.fs.remove` | stages | negative | a function that lists only `Fs.read` is refused at check |
| [stages-outside-folder.cases.toml](../stages-outside-folder.cases.toml), row `std.fs.remove` | stages | failure | inside `uses Fs(folder)` a constant path outside compiles, and is `Denied` only when it runs |
| [stages-fake-disk.cases.toml](../stages-fake-disk.cases.toml), row `std.fs.remove` | stages | positive | under `kavach test` with `Fs = fake`, on a disk in memory |
