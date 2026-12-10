# std.fs.remove_all

`fs.remove_all(path) ! FsError` deletes a folder and everything in it, or a file. It needs `Fs.write` ([spec 14.3](../../../../docs/spec/14-standard-library/03-fs.md)). Every case in this group ends with it, to clean up its own folder.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-clean-a-build-folder](basic-clean-a-build-folder.kav) | basic | positive | a folder with files and folders deleted |
| [forms-named-arguments.cases.toml](../forms-named-arguments.cases.toml) | forms | positive, 1 row | every argument by name: row `remove_all` |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 4 rows | the path as a literal, a variable, an expression and a call's result |
| n/a | types | | it takes paths and plain values of fixed types; it has no type parameter |
| n/a | nest | | it gives no value, so it can't sit inside another expression |
| n/a | chain | | it gives no value to chain on |
| [places-in-a-helper.cases.toml](../places-in-a-helper.cases.toml) | places | positive, 1 row | in a helper that passes its error on with `try`: row `remove_all` |
| [mix-in-a-for-loop.cases.toml](../mix-in-a-for-loop.cases.toml) | mix | positive, 1 row | for each of two files, in a `for` loop: row `remove_all` |
| [mix-in-a-spawned-task.cases.toml](../mix-in-a-spawned-task.cases.toml) | mix | positive, 1 row | in a spawned task, printed after `.wait()`: row `remove_all` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 3 rows | a file, an empty folder, nested folders with a Unicode name |
| [misuse-pub-fn-without-fs-write](misuse-pub-fn-without-fs-write.kav) | misuse | negative | a `pub fn` must list `Fs.write` |
| [fails-outside-its-folder](fails-outside-its-folder.kav) | fails | failure | outside `uses Fs("…")` it is `Denied` |
| n/a | fails | | a path with nothing there: the spec doesn't say whether it fails (open question) |
| [recipes-empty-a-cache-folder](recipes-empty-a-cache-folder.kav) | recipes | positive | a cache deleted and made again, empty |
| [recipes-clean-build-output](recipes-clean-build-output.kav) | recipes | positive | a clean command, and nothing to clean the second time |
| [recipes-keep-the-newest-session](recipes-keep-the-newest-session.kav) | recipes | positive | older session folders deleted with their files |
| [stages-wrong-half.cases.toml](../stages-wrong-half.cases.toml), row `std.fs.remove_all` | stages | negative | a function that lists only `Fs.read` is refused at check |
| [stages-outside-folder.cases.toml](../stages-outside-folder.cases.toml), row `std.fs.remove_all` | stages | failure | inside `uses Fs(folder)` a constant path outside compiles, and is `Denied` only when it runs |
| [stages-fake-disk.cases.toml](../stages-fake-disk.cases.toml), row `std.fs.remove_all` | stages | positive | under `kavach test` with `Fs = fake`, on a disk in memory |
