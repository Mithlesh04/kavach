# std.fs.set_read_only

`fs.set_read_only(path, read_only) ! FsError` makes a file read-only, or writable again, on every system. It needs `Fs.write` ([spec 14.3, File details and permissions](../../../../docs/spec/14-standard-library/03-fs.md#file-details-and-permissions)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-protect-a-config](basic-protect-a-config.kav) | basic | positive | made read-only, as `info` shows |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 5 rows | the `Bool` as a literal, a variable, an expression, a call and a named argument |
| n/a | nest | | it gives no value, so it can't sit inside another expression |
| n/a | chain | | it gives no value to chain on |
| [edges-set-twice-and-back](edges-set-twice-and-back.kav) | edges | positive | set twice, then writable again and written |
| [misuse-text-for-bool](misuse-text-for-bool.kav) | misuse | negative | text where a `Bool` goes |
| [misuse-only-fs-read](misuse-only-fs-read.kav) | misuse | negative | `Fs.read` doesn't allow it |
| [conformance: fs-info-and-permissions](../../../conformance/14-standard-library/fs-info-and-permissions.kav) | basic | positive | read-only on and off |
| [conformance: fs-missing-paths-are-not-found](../../../conformance/14-standard-library/fs-missing-paths-are-not-found.kav) | fails | failure | a missing path is `NotFound` |
| n/a | fails | | writing a read-only file: the spec doesn't say what fails, and an administrator (`root`) may write it anyway |
| [recipes-lock-a-release-folder](recipes-lock-a-release-folder.kav) | recipes | positive | every file of a release locked, then unlocked |
| [stages-wrong-half.cases.toml](../stages-wrong-half.cases.toml), row `std.fs.set_read_only` | stages | negative | a function that lists only `Fs.read` is refused at check |
| [stages-outside-folder.cases.toml](../stages-outside-folder.cases.toml), row `std.fs.set_read_only` | stages | failure | inside `uses Fs(folder)` a constant path outside compiles, and is `Denied` only when it runs |
| [stages-fake-disk-keeps-details.cases.toml](../stages-fake-disk-keeps-details.cases.toml) | stages (fake disk) | positive, 1 row | the disk in memory keeps it, and `info` reads it back |
