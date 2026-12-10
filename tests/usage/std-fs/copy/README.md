# std.fs.copy

`fs.copy(from, to) ! FsError` copies a file, with its permissions; a file already at `to` is replaced. With `uses Fs("…")` both paths must be inside its folders. It needs `Fs.write` ([spec 14.3](../../../../docs/spec/14-standard-library/03-fs.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-back-up-a-file](basic-back-up-a-file.kav) | basic | positive | a backup holds the same text |
| [forms-named-arguments.cases.toml](../forms-named-arguments.cases.toml) | forms | positive, 1 row | every argument by name: row `copy` |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 4 rows | literals, a variable, a call's result, named arguments |
| n/a | types | | it takes paths and plain values of fixed types; it has no type parameter |
| n/a | nest | | it gives no value, so it can't sit inside another expression |
| n/a | chain | | it gives no value to chain on |
| [places-in-a-helper.cases.toml](../places-in-a-helper.cases.toml) | places | positive, 1 row | in a helper that passes its error on with `try`: row `copy` |
| [mix-in-a-for-loop.cases.toml](../mix-in-a-for-loop.cases.toml) | mix | positive, 1 row | for each of two files, in a `for` loop: row `copy` |
| [mix-if-let-on-a-found-name](mix-if-let-on-a-found-name.kav) | mix | positive | a found name opened with `if let`; `?.` and `??` when none is found |
| [mix-catch-each-error.cases.toml](../mix-catch-each-error.cases.toml) | mix | positive, 1 row | in a helper with `try`, caught in `main`, the `FsError` variant named in a `match` arm with a guard: row `copy-missing` |
| [mix-in-a-spawned-task.cases.toml](../mix-in-a-spawned-task.cases.toml) | mix | positive, 1 row | in a spawned task, printed after `.wait()`: row `copy` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 3 rows | an empty file, bytes that aren't UTF-8, a Unicode name |
| [edges-keeps-permissions](edges-keeps-permissions.kav) | edges | positive | the permissions come along |
| [conformance: fs-rename-and-copy-replace-the-target](../../../conformance/14-standard-library/fs-rename-and-copy-replace-the-target.kav) | edges | positive | a file at `to` is replaced |
| [misuse-pub-fn-without-fs-write](misuse-pub-fn-without-fs-write.kav) | misuse | negative | a `pub fn` must list `Fs.write` |
| [conformance: fs-missing-paths-are-not-found](../../../conformance/14-standard-library/fs-missing-paths-are-not-found.kav) | fails | failure | a missing `from` is `NotFound` |
| [conformance: rename-and-copy-stay-inside-the-folder](../../../conformance/08-capabilities/rename-and-copy-stay-inside-the-folder.kav) | fails | failure | a path outside `uses Fs("…")` is `Denied` |
| n/a | fails | | copying a folder: the spec doesn't say which error (open question) |
| [recipes-keep-a-backup-before-saving](recipes-keep-a-backup-before-saving.kav) | recipes | positive | the old version copied to `.bak` before saving |
| [recipes-start-from-templates](recipes-start-from-templates.kav) | recipes | positive | template files copied under the names a dict gives |
| [recipes-keep-three-backups](recipes-keep-three-backups.kav) | recipes | positive | each save makes a numbered backup, and only the three newest stay |
| [stages-wrong-half.cases.toml](../stages-wrong-half.cases.toml), row `std.fs.copy` | stages | negative | a function that lists only `Fs.read` is refused at check |
| [stages-fake-disk.cases.toml](../stages-fake-disk.cases.toml), row `std.fs.copy` | stages | positive | under `kavach test` with `Fs = fake`, on a disk in memory |
| [conformance: rename-and-copy-stay-inside-the-folder](../../../conformance/08-capabilities/rename-and-copy-stay-inside-the-folder.kav) | stages | conformance | outside `uses Fs(folder)`: `Denied` when it runs |
