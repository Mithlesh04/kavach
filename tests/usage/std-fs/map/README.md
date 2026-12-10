# std.fs.map

`fs.map(path, at: 0, len: none) -> Bytes ! FsError` gives a file's contents, or `len` bytes of them from byte `at`, mapped into memory instead of read; a part is clamped to the file as a slice is. It needs `Fs.read` ([spec 14.3, Mapping a file](../../../../docs/spec/14-standard-library/03-fs.md#mapping-a-file)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-check-a-file-header](basic-check-a-file-header.kav) | basic | positive | a file's magic number checked |
| [forms-named-arguments.cases.toml](../forms-named-arguments.cases.toml) | forms | positive, 1 row | every argument by name: row `map` |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 5 rows | the whole, `at` and `len`, `at` alone, `len` alone, `len: 0` |
| n/a | types | | it takes paths and plain values of fixed types; it has no type parameter |
| [nest-same-as-read-bytes](nest-same-as-read-bytes.kav) | nest | positive | mapped bytes equal the bytes read |
| [chain-header-as-text](chain-header-as-text.kav) | chain | positive | a part to text to capitals |
| [places-in-a-helper.cases.toml](../places-in-a-helper.cases.toml) | places | positive, 1 row | in a helper that passes its error on with `try`: row `map` |
| [mix-in-a-for-loop.cases.toml](../mix-in-a-for-loop.cases.toml) | mix | positive, 1 row | for each of two files, in a `for` loop: row `map` |
| [mix-parts-in-a-range-map](mix-parts-in-a-range-map.kav) | mix | positive | a part for each number of a range, in a lambda with `try`, by `at:` and `len:` |
| [mix-catch-each-error.cases.toml](../mix-catch-each-error.cases.toml) | mix | positive, 1 row | in a helper with `try`, caught in `main`, the `FsError` variant named in a `match` arm with a guard: row `map-folder` |
| [mix-in-a-spawned-task.cases.toml](../mix-in-a-spawned-task.cases.toml) | mix | positive, 1 row | in a spawned task, printed after `.wait()`: row `map` |
| [mix-results-in-a-record.cases.toml](../mix-results-in-a-record.cases.toml) | mix | positive, 1 row | kept in a record's field, inside a list, printed whole and in a template: row `map` |
| [conformance: fs-map-gives-the-file-as-bytes](../../../conformance/14-standard-library/fs-map-gives-the-file-as-bytes.kav) | edges | positive | an empty file gives empty `Bytes` |
| [conformance: fs-map-maps-part-of-a-file](../../../conformance/14-standard-library/fs-map-maps-part-of-a-file.kav) | edges | positive | a part past the end, a negative `len` |
| [conformance: fs-map-text-is-checked-utf8](../../../conformance/14-standard-library/fs-map-text-is-checked-utf8.kav) | edges | positive | text of bytes that aren't UTF-8 is `none` |
| [misuse-pub-fn-without-fs-read](misuse-pub-fn-without-fs-read.kav) | misuse | negative | a `pub fn` must list `Fs.read` |
| [conformance: fs-map-of-a-missing-file-or-folder-fails](../../../conformance/14-standard-library/fs-map-of-a-missing-file-or-folder-fails.kav) | fails | failure | `NotFound` and `IsFolder` |
| [recipes-read-a-header-by-its-length](recipes-read-a-header-by-its-length.kav) | recipes | positive | only the length, then only the header, mapped |
| [recipes-read-one-record-at-a-time](recipes-read-one-record-at-a-time.kav) | recipes | positive | fixed-size records mapped one at a time; a part past the end is empty |
| [recipes-check-a-file-signature](recipes-check-a-file-signature.kav) | recipes | positive | only the first 4 bytes mapped to check a signature |
| [stages-wrong-half.cases.toml](../stages-wrong-half.cases.toml), row `std.fs.map` | stages | negative | a function that lists only `Fs.write` is refused at check |
| [stages-outside-folder.cases.toml](../stages-outside-folder.cases.toml), row `std.fs.map` | stages | failure | inside `uses Fs(folder)` a constant path outside compiles, and is `Denied` only when it runs |
| [stages-fake-disk.cases.toml](../stages-fake-disk.cases.toml), row `std.fs.map` | stages | positive | under `kavach test` with `Fs = fake`, on a disk in memory |
