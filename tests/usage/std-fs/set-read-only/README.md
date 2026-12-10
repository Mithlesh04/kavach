# std.fs.set_read_only

`fs.set_read_only(path, read_only) ! FsError` makes a file read-only, or writable again, on every system. It needs `Fs.write` ([spec 14.3, File details and permissions](../../../../docs/spec/14-standard-library/03-fs.md#file-details-and-permissions)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-protect-a-config](basic-protect-a-config.kav) | basic | positive | made read-only, as `info` shows |
| [conformance: fs-info-and-permissions](../../../conformance/14-standard-library/fs-info-and-permissions.kav) | basic | positive | read-only on and off |
| [forms-named-arguments.cases.toml](../forms-named-arguments.cases.toml) | forms | positive, 1 row | every argument by name: row `set_read_only` |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 5 rows | the `Bool` as a literal, a variable, an expression, a call and a named argument |
| n/a | types | | it takes paths and plain values of fixed types; it has no type parameter |
| n/a | nest | | it gives no value, so it can't sit inside another expression |
| n/a | chain | | it gives no value to chain on |
| [places-in-a-helper.cases.toml](../places-in-a-helper.cases.toml) | places | positive, 1 row | in a helper that passes its error on with `try`: row `set_read_only` |
| [mix-in-a-for-loop.cases.toml](../mix-in-a-for-loop.cases.toml) | mix | positive, 1 row | for each of two files, in a `for` loop: row `set_read_only` |
| [mix-if-else-on-info](mix-if-else-on-info.kav) | mix | positive | only some files in a `for` loop; an `if` expression on what `info` reads |
| [mix-catch-each-error.cases.toml](../mix-catch-each-error.cases.toml) | mix | positive, 1 row | in a helper with `try`, caught in `main`, the `FsError` variant named in a `match` arm with a guard: row `set-read-only-missing` |
| [mix-in-a-spawned-task.cases.toml](../mix-in-a-spawned-task.cases.toml) | mix | positive, 1 row | in a spawned task, printed after `.wait()`: row `set_read_only` |
| [mix-in-a-test-block.cases.toml](../mix-in-a-test-block.cases.toml) | mix | positive, 1 row | in a `test` block with `Fs = fake`, after a loop of writes: row `set-read-only-each` |
| [edges-set-twice-and-back](edges-set-twice-and-back.kav) | edges | positive | set twice, then writable again and written |
| [misuse-text-for-bool](misuse-text-for-bool.kav) | misuse | negative | text where a `Bool` goes |
| [misuse-only-fs-read](misuse-only-fs-read.kav) | misuse | negative | `Fs.read` doesn't allow it |
| [conformance: fs-missing-paths-are-not-found](../../../conformance/14-standard-library/fs-missing-paths-are-not-found.kav) | fails | failure | a missing path is `NotFound` |
| n/a | fails | | writing a read-only file: the spec doesn't say what fails, and an administrator (`root`) may write it anyway |
| [recipes-lock-a-release-folder](recipes-lock-a-release-folder.kav) | recipes | positive | every file of a release locked, then unlocked |
| [recipes-lock-finished-reports](recipes-lock-finished-reports.kav) | recipes | positive | files ending in .final locked, shown, and unlocked to clean up |
| [recipes-unlock-edit-and-lock-again](recipes-unlock-edit-and-lock-again.kav) | recipes | positive | a locked file unlocked for one edit and locked again |
| [stages-wrong-half.cases.toml](../stages-wrong-half.cases.toml), row `std.fs.set_read_only` | stages | negative | a function that lists only `Fs.read` is refused at check |
| [stages-outside-folder.cases.toml](../stages-outside-folder.cases.toml), row `std.fs.set_read_only` | stages | failure | inside `uses Fs(folder)` a constant path outside compiles, and is `Denied` only when it runs |
| [stages-fake-disk-keeps-details.cases.toml](../stages-fake-disk-keeps-details.cases.toml) | stages (fake disk) | positive, 1 row | the disk in memory keeps it, and `info` reads it back |
