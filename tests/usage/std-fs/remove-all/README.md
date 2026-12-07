# std.fs.remove_all

`fs.remove_all(path) ! FsError` deletes a folder and everything in it, or a file. It needs `Fs.write` ([spec 14.3](../../../../docs/spec/14-standard-library/03-fs.md)). Every case in this group ends with it, to clean up its own folder.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-clean-a-build-folder](basic-clean-a-build-folder.kav) | basic | positive | a folder with files and folders deleted |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 4 rows | the path as a literal, a variable, an expression and a call's result |
| n/a | nest | | it gives no value, so it can't sit inside another expression |
| n/a | chain | | it gives no value to chain on |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 3 rows | a file, an empty folder, nested folders with a Unicode name |
| [fails-outside-its-folder](fails-outside-its-folder.kav) | fails | failure | outside `uses Fs("…")` it is `Denied` |
| [misuse-pub-fn-without-fs-write](misuse-pub-fn-without-fs-write.kav) | misuse | negative | a `pub fn` must list `Fs.write` |
| n/a | fails | | a path with nothing there: the spec doesn't say whether it fails (open question) |
| [recipes-empty-a-cache-folder](recipes-empty-a-cache-folder.kav) | recipes | positive | a cache deleted and made again, empty |
| [stages-wrong-half.cases.toml](../stages-wrong-half.cases.toml), row `std.fs.remove_all` | stages | negative | a function that lists only `Fs.read` is refused at check |
| [stages-outside-folder.cases.toml](../stages-outside-folder.cases.toml), row `std.fs.remove_all` | stages | failure | inside `uses Fs(folder)` a constant path outside compiles, and is `Denied` only when it runs |
| [stages-fake-disk.cases.toml](../stages-fake-disk.cases.toml), row `std.fs.remove_all` | stages | positive | under `kavach test` with `Fs = fake`, on a disk in memory |
