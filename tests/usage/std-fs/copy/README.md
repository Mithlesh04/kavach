# std.fs.copy

`fs.copy(from, to) ! FsError` copies a file, with its permissions; a file already at `to` is replaced. With `uses Fs("…")` both paths must be inside its folders. It needs `Fs.write` ([spec 14.3](../../../../docs/spec/14-standard-library/03-fs.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-back-up-a-file](basic-back-up-a-file.kav) | basic | positive | a backup holds the same text |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 4 rows | literals, a variable, a call's result, named arguments |
| n/a | nest | | it gives no value, so it can't sit inside another expression |
| n/a | chain | | it gives no value to chain on |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 3 rows | an empty file, bytes that aren't UTF-8, a Unicode name |
| [edges-keeps-permissions](edges-keeps-permissions.kav) | edges | positive | the permissions come along |
| [misuse-pub-fn-without-fs-write](misuse-pub-fn-without-fs-write.kav) | misuse | negative | a `pub fn` must list `Fs.write` |
| [conformance: fs-rename-and-copy-replace-the-target](../../../conformance/14-standard-library/fs-rename-and-copy-replace-the-target.kav) | edges | positive | a file at `to` is replaced |
| [conformance: fs-missing-paths-are-not-found](../../../conformance/14-standard-library/fs-missing-paths-are-not-found.kav) | fails | failure | a missing `from` is `NotFound` |
| [conformance: rename-and-copy-stay-inside-the-folder](../../../conformance/08-capabilities/rename-and-copy-stay-inside-the-folder.kav) | fails | failure | a path outside `uses Fs("…")` is `Denied` |
| n/a | fails | | copying a folder: the spec doesn't say which error (open question) |
| [recipes-keep-a-backup-before-saving](recipes-keep-a-backup-before-saving.kav) | recipes | positive | the old version copied to `.bak` before saving |
| [stages-wrong-half.cases.toml](../stages-wrong-half.cases.toml), row `std.fs.copy` | stages | negative | a function that lists only `Fs.read` is refused at check |
| [stages-fake-disk.cases.toml](../stages-fake-disk.cases.toml), row `std.fs.copy` | stages | positive | under `kavach test` with `Fs = fake`, on a disk in memory |
| [conformance: rename-and-copy-stay-inside-the-folder](../../../conformance/08-capabilities/rename-and-copy-stay-inside-the-folder.kav) | stages | conformance | outside `uses Fs(folder)`: `Denied` when it runs |
