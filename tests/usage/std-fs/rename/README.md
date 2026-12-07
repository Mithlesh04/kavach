# std.fs.rename

`fs.rename(from, to) ! FsError` moves or renames a file or folder; a file already at `to` is replaced. With `uses Fs("…")` both paths must be inside its folders. It needs `Fs.write` ([spec 14.3](../../../../docs/spec/14-standard-library/03-fs.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-publish-a-draft](basic-publish-a-draft.kav) | basic | positive | a file gets a new name |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 4 rows | literals, variables, a call's result, named arguments |
| n/a | nest | | it gives no value, so it can't sit inside another expression |
| n/a | chain | | it gives no value to chain on |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 3 rows | a whole folder, into another folder, a Unicode name |
| [misuse-only-fs-read](misuse-only-fs-read.kav) | misuse | negative | `Fs.read` doesn't allow it |
| [conformance: fs-rename-and-copy-replace-the-target](../../../conformance/14-standard-library/fs-rename-and-copy-replace-the-target.kav) | edges | positive | a file at `to` is replaced; folders move |
| [conformance: fs-missing-paths-are-not-found](../../../conformance/14-standard-library/fs-missing-paths-are-not-found.kav) | fails | failure | a missing `from` is `NotFound` |
| [conformance: rename-and-copy-stay-inside-the-folder](../../../conformance/08-capabilities/rename-and-copy-stay-inside-the-folder.kav) | fails | failure | a path outside `uses Fs("…")` is `Denied` |
| [recipes-save-through-a-part-file](recipes-save-through-a-part-file.kav) | recipes | positive | a `.part` file renamed over the old one |
| [stages-wrong-half.cases.toml](../stages-wrong-half.cases.toml), row `std.fs.rename` | stages | negative | a function that lists only `Fs.read` is refused at check |
| [stages-fake-disk.cases.toml](../stages-fake-disk.cases.toml), row `std.fs.rename` | stages | positive | under `kavach test` with `Fs = fake`, on a disk in memory |
| [conformance: rename-and-copy-stay-inside-the-folder](../../../conformance/08-capabilities/rename-and-copy-stay-inside-the-folder.kav) | stages | conformance | outside `uses Fs(folder)`: `Denied` when it runs |
