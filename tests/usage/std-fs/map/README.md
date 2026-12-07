# std.fs.map

`fs.map(path, at: 0, len: none) -> Bytes ! FsError` gives a file's contents, or `len` bytes of them from byte `at`, mapped into memory instead of read; a part is clamped to the file as a slice is. It needs `Fs.read` ([spec 14.3, Mapping a file](../../../../docs/spec/14-standard-library/03-fs.md#mapping-a-file)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-check-a-file-header](basic-check-a-file-header.kav) | basic | positive | a file's magic number checked |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 5 rows | the whole, `at` and `len`, `at` alone, `len` alone, `len: 0` |
| [nest-same-as-read-bytes](nest-same-as-read-bytes.kav) | nest | positive | mapped bytes equal the bytes read |
| [chain-header-as-text](chain-header-as-text.kav) | chain | positive | a part to text to capitals |
| [misuse-pub-fn-without-fs-read](misuse-pub-fn-without-fs-read.kav) | misuse | negative | a `pub fn` must list `Fs.read` |
| [conformance: fs-map-gives-the-file-as-bytes](../../../conformance/14-standard-library/fs-map-gives-the-file-as-bytes.kav) | edges | positive | an empty file gives empty `Bytes` |
| [conformance: fs-map-maps-part-of-a-file](../../../conformance/14-standard-library/fs-map-maps-part-of-a-file.kav) | edges | positive | a part past the end, a negative `len` |
| [conformance: fs-map-text-is-checked-utf8](../../../conformance/14-standard-library/fs-map-text-is-checked-utf8.kav) | edges | positive | text of bytes that aren't UTF-8 is `none` |
| [conformance: fs-map-of-a-missing-file-or-folder-fails](../../../conformance/14-standard-library/fs-map-of-a-missing-file-or-folder-fails.kav) | fails | failure | `NotFound` and `IsFolder` |
| [recipes-read-a-header-by-its-length](recipes-read-a-header-by-its-length.kav) | recipes | positive | only the length, then only the header, mapped |
| [stages-wrong-half.cases.toml](../stages-wrong-half.cases.toml), row `std.fs.map` | stages | negative | a function that lists only `Fs.write` is refused at check |
| [stages-outside-folder.cases.toml](../stages-outside-folder.cases.toml), row `std.fs.map` | stages | failure | inside `uses Fs(folder)` a constant path outside compiles, and is `Denied` only when it runs |
| [stages-fake-disk.cases.toml](../stages-fake-disk.cases.toml), row `std.fs.map` | stages | positive | under `kavach test` with `Fs = fake`, on a disk in memory |
