# std.fs.copy_all

`fs.copy_all(from, to) ! FsError` copies the folder `from`, with everything in it, to `to`, making `to` and the folders under it; files already there are replaced and others kept. Links are copied as links. Of a file, it copies the file. It needs `Fs.write` ([spec 14.3, Copying a folder](../../../../docs/spec/14-standard-library/03-fs.md#copying-a-folder)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-back-up-a-site](basic-back-up-a-site.kav) | basic | positive | a folder copied to a new, deeper place |
| [forms-named-arguments.cases.toml](../forms-named-arguments.cases.toml) | forms | positive, 1 row | every argument by name: row `copy_all` |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 4 rows | literals, a variable, a call's result, named arguments |
| n/a | types | | it takes paths and plain values of fixed types; it has no type parameter |
| n/a | nest | | it gives no value, so it can't sit inside another expression |
| n/a | chain | | it gives no value to chain on |
| [places-in-a-helper.cases.toml](../places-in-a-helper.cases.toml) | places | positive, 1 row | in a helper that passes its error on with `try`: row `copy_all` |
| [mix-in-a-for-loop.cases.toml](../mix-in-a-for-loop.cases.toml) | mix | positive, 1 row | for each of two files, in a `for` loop: row `copy_all` |
| [mix-catch-each-error.cases.toml](../mix-catch-each-error.cases.toml) | mix | positive, 1 row | in a helper with `try`, caught in `main`, the `FsError` variant named in a `match` arm with a guard: row `copy-all-into-itself` |
| [mix-in-a-spawned-task.cases.toml](../mix-in-a-spawned-task.cases.toml) | mix | positive, 1 row | in a spawned task, printed after `.wait()`: row `copy_all` |
| [mix-in-a-test-block.cases.toml](../mix-in-a-test-block.cases.toml) | mix | positive, 1 row | in a `test` block with `Fs = fake`, after a loop of writes: row `copy-all` |
| [edges-empty-folder](edges-empty-folder.kav) | edges | positive | an empty folder |
| [conformance: fs-copy-all-merges-a-folder-into-its-target](../../../conformance/14-standard-library/fs-copy-all-merges-a-folder-into-its-target.kav) | edges | positive | merged into a folder; a file copied as `fs.copy` does |
| [conformance: fs-copy-all-copies-links-as-links](../../../conformance/14-standard-library/fs-copy-all-copies-links-as-links.kav) | edges | positive | links stay links |
| [misuse-only-fs-read](misuse-only-fs-read.kav) | misuse | negative | `Fs.read` doesn't allow it |
| [conformance: fs-copy-all-refuses-a-copy-into-itself](../../../conformance/14-standard-library/fs-copy-all-refuses-a-copy-into-itself.kav) | fails | failure | a target inside `from` fails first |
| [conformance: rename-and-copy-stay-inside-the-folder](../../../conformance/08-capabilities/rename-and-copy-stay-inside-the-folder.kav) | fails | failure | a path outside `uses Fs("…")` is `Denied` |
| [recipes-snapshot-before-a-change](recipes-snapshot-before-a-change.kav) | recipes | positive | a snapshot of a project before a change |
| [recipes-merge-into-an-old-backup](recipes-merge-into-an-old-backup.kav) | recipes | positive | a site copied over an old backup: replaced, added and kept pages |
| [recipes-refuse-a-backup-inside-itself](recipes-refuse-a-backup-inside-itself.kav) | recipes | positive | a copy into the folder itself is refused before anything is copied |
| [stages-wrong-half.cases.toml](../stages-wrong-half.cases.toml), row `std.fs.copy_all` | stages | negative | a function that lists only `Fs.read` is refused at check |
| [stages-fake-disk.cases.toml](../stages-fake-disk.cases.toml), row `std.fs.copy_all` | stages | positive | under `kavach test` with `Fs = fake`, on a disk in memory |
| [conformance: rename-and-copy-stay-inside-the-folder](../../../conformance/08-capabilities/rename-and-copy-stay-inside-the-folder.kav) | stages | conformance | outside `uses Fs(folder)`: `Denied` when it runs |
