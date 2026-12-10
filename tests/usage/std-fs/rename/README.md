# std.fs.rename

`fs.rename(from, to) ! FsError` moves or renames a file or folder; a file already at `to` is replaced. With `uses Fs("…")` both paths must be inside its folders. It needs `Fs.write` ([spec 14.3](../../../../docs/spec/14-standard-library/03-fs.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-publish-a-draft](basic-publish-a-draft.kav) | basic | positive | a file gets a new name |
| [forms-named-arguments.cases.toml](../forms-named-arguments.cases.toml) | forms | positive, 1 row | every argument by name: row `rename` |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 4 rows | literals, variables, a call's result, named arguments |
| n/a | types | | it takes paths and plain values of fixed types; it has no type parameter |
| n/a | nest | | it gives no value, so it can't sit inside another expression |
| n/a | chain | | it gives no value to chain on |
| [places-in-a-helper.cases.toml](../places-in-a-helper.cases.toml) | places | positive, 1 row | in a helper that passes its error on with `try`: row `rename` |
| [mix-in-a-for-loop.cases.toml](../mix-in-a-for-loop.cases.toml) | mix | positive, 1 row | for each of two files, in a `for` loop: row `rename` |
| [mix-pairs-in-a-list-of-tuples](mix-pairs-in-a-list-of-tuples.kav) | mix | positive | each `(from, to)` tuple of a list taken apart in a `for` loop |
| [mix-catch-each-error.cases.toml](../mix-catch-each-error.cases.toml) | mix | positive, 1 row | in a helper with `try`, caught in `main`, the `FsError` variant named in a `match` arm with a guard: row `rename-missing` |
| [mix-in-a-spawned-task.cases.toml](../mix-in-a-spawned-task.cases.toml) | mix | positive, 1 row | in a spawned task, printed after `.wait()`: row `rename` |
| [mix-in-a-test-block.cases.toml](../mix-in-a-test-block.cases.toml) | mix | positive, 1 row | in a `test` block with `Fs = fake`, after a loop of writes: row `rename-each` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 3 rows | a whole folder, into another folder, a Unicode name |
| [conformance: fs-rename-and-copy-replace-the-target](../../../conformance/14-standard-library/fs-rename-and-copy-replace-the-target.kav) | edges | positive | a file at `to` is replaced; folders move |
| [misuse-only-fs-read](misuse-only-fs-read.kav) | misuse | negative | `Fs.read` doesn't allow it |
| [conformance: fs-missing-paths-are-not-found](../../../conformance/14-standard-library/fs-missing-paths-are-not-found.kav) | fails | failure | a missing `from` is `NotFound` |
| [conformance: rename-and-copy-stay-inside-the-folder](../../../conformance/08-capabilities/rename-and-copy-stay-inside-the-folder.kav) | fails | failure | a path outside `uses Fs("…")` is `Denied` |
| [recipes-save-through-a-part-file](recipes-save-through-a-part-file.kav) | recipes | positive | a `.part` file renamed over the old one |
| [recipes-rotate-logs](recipes-rotate-logs.kav) | recipes | positive | a log rotator keeps two old days, replacing the oldest |
| [recipes-move-done-tasks](recipes-move-done-tasks.kav) | recipes | positive | task files marked done moved to the done folder |
| [stages-wrong-half.cases.toml](../stages-wrong-half.cases.toml), row `std.fs.rename` | stages | negative | a function that lists only `Fs.read` is refused at check |
| [stages-fake-disk.cases.toml](../stages-fake-disk.cases.toml), row `std.fs.rename` | stages | positive | under `kavach test` with `Fs = fake`, on a disk in memory |
| [conformance: rename-and-copy-stay-inside-the-folder](../../../conformance/08-capabilities/rename-and-copy-stay-inside-the-folder.kav) | stages | conformance | outside `uses Fs(folder)`: `Denied` when it runs |
