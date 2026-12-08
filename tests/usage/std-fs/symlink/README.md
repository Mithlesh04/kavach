# std.fs.symlink

`fs.symlink(target, link) ! FsError` makes a symbolic link at `link` that points to `target`, kept as written: a relative `target` is relative to the link's folder. Windows allows it only in Developer Mode or with administrator rights, and otherwise fails with `Denied`, so the cases that make links run on Linux and macOS. It needs `Fs.write` ([spec 14.3](../../../../docs/spec/14-standard-library/03-fs.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-read-through-a-link](basic-read-through-a-link.kav) | basic | positive | a file read through a link |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 4 rows | a name, a path through `..`, a variable, named arguments |
| n/a | nest | | it gives no value, so it can't sit inside another expression |
| n/a | chain | | it gives no value to chain on |
| [misuse-only-fs-read](misuse-only-fs-read.kav) | misuse | negative | `Fs.read` doesn't allow it |
| [conformance: fs-symlinks-are-relative-to-their-folder](../../../conformance/14-standard-library/fs-symlinks-are-relative-to-their-folder.kav) | edges | positive | a relative target; `info` describes the link |
| [conformance: rename-and-copy-stay-inside-the-folder](../../../conformance/08-capabilities/rename-and-copy-stay-inside-the-folder.kav) | fails | failure | a path outside `uses Fs("…")` is `Denied` |
| n/a | edges | | a link to nothing, or at a path already taken: the spec doesn't say (open question) |
| [recipes-point-current-at-a-release](recipes-point-current-at-a-release.kav) | recipes | positive | a `current` link to the release in use |
| [stages-wrong-half.cases.toml](../stages-wrong-half.cases.toml), row `std.fs.symlink` | stages | negative | a function that lists only `Fs.read` is refused at check |
| [conformance: rename-and-copy-stay-inside-the-folder](../../../conformance/08-capabilities/rename-and-copy-stay-inside-the-folder.kav) | stages | conformance | outside `uses Fs(folder)`: `Denied` when it runs |
| [stages-fake-disk-keeps-details.cases.toml](../stages-fake-disk-keeps-details.cases.toml) | stages (fake disk) | positive, 1 row | the disk in memory keeps it, and `info` reads it back |
