# std.fs.info

`fs.info(path) -> FileInfo ! FsError` describes what is at `path`: its `kind` (`File`, `Folder` or `Link`), `size` in bytes (0 for a folder), `modified_ms`, `read_only`, `permissions`, `owner` and `group`. A link is described itself. It needs `Fs.read` ([spec 14.3, File details and permissions](../../../../docs/spec/14-standard-library/03-fs.md#file-details-and-permissions)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-size-of-a-report](basic-size-of-a-report.kav) | basic | positive | kind and size |
| [conformance: fs-info-and-permissions](../../../conformance/14-standard-library/fs-info-and-permissions.kav) | basic | positive | kind, size, read-only, a folder's size 0 |
| [forms-named-arguments.cases.toml](../forms-named-arguments.cases.toml) | forms | positive, 1 row | every argument by name: row `info` |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 4 rows | the path as a literal, a variable, an expression and a call's result |
| n/a | types | | it takes paths and plain values of fixed types; it has no type parameter |
| [nest-sizes-added-up](nest-sizes-added-up.kav) | nest | positive | two sizes added inside one expression |
| n/a | chain | | it gives a record; its fields are read, as in `nest`, and have no further calls to chain |
| [places-in-a-helper.cases.toml](../places-in-a-helper.cases.toml) | places | positive, 1 row | in a helper that passes its error on with `try`: row `info` |
| [mix-in-a-for-loop.cases.toml](../mix-in-a-for-loop.cases.toml) | mix | positive, 1 row | for each of two files, in a `for` loop: row `info` |
| [mix-generic-largest](mix-generic-largest.kav) | mix | positive | sizes gathered by a lambda with `try`, given to a generic function with a bound |
| [mix-catch-each-error.cases.toml](../mix-catch-each-error.cases.toml) | mix | positive, 1 row | in a helper with `try`, caught in `main`, the `FsError` variant named in a `match` arm with a guard: row `info-missing` |
| [mix-in-a-spawned-task.cases.toml](../mix-in-a-spawned-task.cases.toml) | mix | positive, 1 row | in a spawned task, printed after `.wait()`: row `info` |
| [mix-in-a-test-block.cases.toml](../mix-in-a-test-block.cases.toml) | mix | positive, 1 row | in a `test` block with `Fs = fake`, after a loop of writes: row `info-sum` |
| [mix-results-in-a-record.cases.toml](../mix-results-in-a-record.cases.toml) | mix | positive, 1 row | kept in a record's field, inside a list, printed whole and in a template: row `info` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | empty, one byte, two-byte and three-byte UTF-8 characters |
| [edges-kind-of-each-thing](edges-kind-of-each-thing.kav) | edges | positive | `match` on the kind of a file and a folder |
| [conformance: fs-info-gives-size-and-a-recent-moment](../../../conformance/14-standard-library/fs-info-gives-size-and-a-recent-moment.kav) | edges | positive | `modified_ms` is a recent moment |
| [conformance: fs-symlinks-are-relative-to-their-folder](../../../conformance/14-standard-library/fs-symlinks-are-relative-to-their-folder.kav) | edges | positive | a link is described itself |
| [misuse-pub-fn-without-fs-read](misuse-pub-fn-without-fs-read.kav) | misuse | negative | a `pub fn` must list `Fs.read` |
| [conformance: fs-missing-paths-are-not-found](../../../conformance/14-standard-library/fs-missing-paths-are-not-found.kav) | fails | failure | a missing path is `NotFound` |
| [recipes-find-the-largest-file](recipes-find-the-largest-file.kav) | recipes | positive | the largest file of a folder |
| [recipes-largest-files-first](recipes-largest-files-first.kav) | recipes | positive | sizes gathered in a dict and shown largest first |
| [recipes-which-files-are-locked](recipes-which-files-are-locked.kav) | recipes | positive | which files are read-only, then unlocked to clean up |
| [stages-wrong-half.cases.toml](../stages-wrong-half.cases.toml), row `std.fs.info` | stages | negative | a function that lists only `Fs.write` is refused at check |
| [stages-outside-folder.cases.toml](../stages-outside-folder.cases.toml), row `std.fs.info` | stages | failure | inside `uses Fs(folder)` a constant path outside compiles, and is `Denied` only when it runs |
| [stages-fake-disk.cases.toml](../stages-fake-disk.cases.toml), row `std.fs.info` | stages | positive | under `kavach test` with `Fs = fake`, on a disk in memory |
