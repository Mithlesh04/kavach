# std.fs.info

`fs.info(path) -> FileInfo ! FsError` describes what is at `path`: its `kind` (`File`, `Folder` or `Link`), `size` in bytes (0 for a folder), `modified_ms`, `read_only`, `permissions`, `owner` and `group`. A link is described itself. It needs `Fs.read` ([spec 14.3, File details and permissions](../../../../docs/spec/14-standard-library/03-fs.md#file-details-and-permissions)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-size-of-a-report](basic-size-of-a-report.kav) | basic | positive | kind and size |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 4 rows | the path as a literal, a variable, an expression and a call's result |
| [nest-sizes-added-up](nest-sizes-added-up.kav) | nest | positive | two sizes added inside one expression |
| n/a | chain | | it gives a record; its fields are read, as in `nest`, and have no further calls to chain |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | empty, one byte, two-byte and three-byte UTF-8 characters |
| [edges-kind-of-each-thing](edges-kind-of-each-thing.kav) | edges | positive | `match` on the kind of a file and a folder |
| [misuse-pub-fn-without-fs-read](misuse-pub-fn-without-fs-read.kav) | misuse | negative | a `pub fn` must list `Fs.read` |
| [conformance: fs-info-and-permissions](../../../conformance/14-standard-library/fs-info-and-permissions.kav) | basic | positive | kind, size, read-only, a folder's size 0 |
| [conformance: fs-info-gives-size-and-a-recent-moment](../../../conformance/14-standard-library/fs-info-gives-size-and-a-recent-moment.kav) | edges | positive | `modified_ms` is a recent moment |
| [conformance: fs-symlinks-are-relative-to-their-folder](../../../conformance/14-standard-library/fs-symlinks-are-relative-to-their-folder.kav) | edges | positive | a link is described itself |
| [conformance: fs-missing-paths-are-not-found](../../../conformance/14-standard-library/fs-missing-paths-are-not-found.kav) | fails | failure | a missing path is `NotFound` |
| [recipes-find-the-largest-file](recipes-find-the-largest-file.kav) | recipes | positive | the largest file of a folder |
| [stages-wrong-half.cases.toml](../stages-wrong-half.cases.toml), row `std.fs.info` | stages | negative | a function that lists only `Fs.write` is refused at check |
| [stages-outside-folder.cases.toml](../stages-outside-folder.cases.toml), row `std.fs.info` | stages | failure | inside `uses Fs(folder)` a constant path outside compiles, and is `Denied` only when it runs |
| [stages-fake-disk.cases.toml](../stages-fake-disk.cases.toml), row `std.fs.info` | stages | positive | under `kavach test` with `Fs = fake`, on a disk in memory |
