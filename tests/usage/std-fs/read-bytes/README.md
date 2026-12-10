# std.fs.read_bytes

`fs.read_bytes(path) -> Bytes ! FsError` gives a file's contents as `Bytes` ([2.13](../../../../docs/spec/02-types/13-bytes.md)), whatever they hold: a file that isn't UTF-8 is still read. It needs `Fs.read` ([spec 14.3](../../../../docs/spec/14-standard-library/03-fs.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-read-a-text-file-as-bytes](basic-read-a-text-file-as-bytes.kav) | basic | positive | a text file read as its UTF-8 bytes |
| [conformance: files-hold-bytes](../../../conformance/14-standard-library/files-hold-bytes.kav) | basic | positive | bytes written and read back |
| [forms-named-arguments.cases.toml](../forms-named-arguments.cases.toml) | forms | positive, 1 row | every argument by name: row `read_bytes` |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 3 rows | the path as a literal, a variable and a call's result |
| n/a | types | | it takes paths and plain values of fixed types; it has no type parameter |
| [nest-count-the-bytes](nest-count-the-bytes.kav) | nest | positive | the bytes used inside a comparison |
| [chain-bytes-to-upper-text](chain-bytes-to-upper-text.kav) | chain | positive | bytes to text to capitals |
| [places-in-a-helper.cases.toml](../places-in-a-helper.cases.toml) | places | positive, 1 row | in a helper that passes its error on with `try`: row `read_bytes` |
| [mix-in-a-for-loop.cases.toml](../mix-in-a-for-loop.cases.toml) | mix | positive, 1 row | for each of two files, in a `for` loop: row `read_bytes` |
| [mix-compare-two-files](mix-compare-two-files.kav) | mix | positive | two files' bytes compared with `==` in an `if` expression |
| [mix-catch-each-error.cases.toml](../mix-catch-each-error.cases.toml) | mix | positive, 1 row | in a helper with `try`, caught in `main`, the `FsError` variant named in a `match` arm with a guard: row `read-bytes-folder` |
| [mix-in-a-spawned-task.cases.toml](../mix-in-a-spawned-task.cases.toml) | mix | positive, 1 row | in a spawned task, printed after `.wait()`: row `read_bytes` |
| [mix-in-a-test-block.cases.toml](../mix-in-a-test-block.cases.toml) | mix | positive, 1 row | in a `test` block with `Fs = fake`, after a loop of writes: row `read-bytes-sum` |
| [mix-results-in-a-record.cases.toml](../mix-results-in-a-record.cases.toml) | mix | positive, 1 row | kept in a record's field, inside a list, printed whole and in a template: row `read_bytes` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | empty, one byte, 0 and 255, not UTF-8 |
| [misuse-pub-fn-without-fs-read](misuse-pub-fn-without-fs-read.kav) | misuse | negative | a `pub fn` must list `Fs.read` |
| [conformance: fs-missing-paths-are-not-found](../../../conformance/14-standard-library/fs-missing-paths-are-not-found.kav) | fails | failure | a missing file is `NotFound` |
| [conformance: fs-a-folder-is-not-a-file](../../../conformance/14-standard-library/fs-a-folder-is-not-a-file.kav) | fails | failure | a folder is refused |
| [recipes-tell-a-picture-by-its-first-bytes](recipes-tell-a-picture-by-its-first-bytes.kav) | recipes | positive | a file's kind told from its first bytes |
| [recipes-are-two-files-the-same](recipes-are-two-files-the-same.kav) | recipes | positive | pairs of files compared byte for byte |
| [recipes-text-or-binary](recipes-text-or-binary.kav) | recipes | positive | zero bytes counted to tell binary files from text |
| [stages-wrong-half.cases.toml](../stages-wrong-half.cases.toml), row `std.fs.read_bytes` | stages | negative | a function that lists only `Fs.write` is refused at check |
| [stages-outside-folder.cases.toml](../stages-outside-folder.cases.toml), row `std.fs.read_bytes` | stages | failure | inside `uses Fs(folder)` a constant path outside compiles, and is `Denied` only when it runs |
| [stages-fake-disk.cases.toml](../stages-fake-disk.cases.toml), row `std.fs.read_bytes` | stages | positive | under `kavach test` with `Fs = fake`, on a disk in memory |
