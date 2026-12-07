# std.fs.remove

`fs.remove(path) ! FsError` deletes a file or an empty folder; a folder that still holds something is `NotEmpty` (`fs.remove_all` removes it all). It needs `Fs.write` ([spec 14.3](../../../../docs/spec/14-standard-library/03-fs.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-delete-a-temp-file](basic-delete-a-temp-file.kav) | basic | positive | a file deleted |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 4 rows | the path as a literal, a variable, an expression and a call's result |
| n/a | nest | | it gives no value, so it can't sit inside another expression |
| n/a | chain | | it gives no value to chain on |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 3 rows | an empty folder, an empty file, a Unicode name |
| [fails-outside-its-folder](fails-outside-its-folder.kav) | fails | failure | outside `uses Fs("…")` it is `Denied` |
| [misuse-only-fs-read](misuse-only-fs-read.kav) | misuse | negative | `Fs.read` doesn't allow it |
| [conformance: fs-remove-refuses-a-folder-with-files](../../../conformance/14-standard-library/fs-remove-refuses-a-folder-with-files.kav) | fails | failure | a folder with files is `NotEmpty` |
| [conformance: fs-missing-paths-are-not-found](../../../conformance/14-standard-library/fs-missing-paths-are-not-found.kav) | fails | failure | a missing path is `NotFound` |
| [recipes-delete-temporary-files](recipes-delete-temporary-files.kav) | recipes | positive | `.tmp` files deleted, the rest kept |
| [stages-wrong-half.cases.toml](../stages-wrong-half.cases.toml), row `std.fs.remove` | stages | negative | a function that lists only `Fs.read` is refused at check |
| [stages-outside-folder.cases.toml](../stages-outside-folder.cases.toml), row `std.fs.remove` | stages | failure | inside `uses Fs(folder)` a constant path outside compiles, and is `Denied` only when it runs |
| [stages-fake-disk.cases.toml](../stages-fake-disk.cases.toml), row `std.fs.remove` | stages | positive | under `kavach test` with `Fs = fake`, on a disk in memory |
