# std.fs.write_bytes

`fs.write_bytes(path, data) ! FsError` replaces a file with the `Bytes` `data`, atomically, like `write_text`. It needs `Fs.write` ([spec 14.3](../../../../docs/spec/14-standard-library/03-fs.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-save-an-image-header](basic-save-an-image-header.kav) | basic | positive | a PNG signature saved and read back |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 5 rows | a literal, a variable, a slice, joined bytes, the bytes of a text |
| n/a | nest | | it gives no value, so it can't sit inside another expression |
| n/a | chain | | it gives no value to chain on |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | no bytes, a zero byte, 255, not UTF-8 |
| [misuse-text-for-bytes](misuse-text-for-bytes.kav) | misuse | negative | text where `Bytes` go |
| [misuse-pub-fn-without-fs-write](misuse-pub-fn-without-fs-write.kav) | misuse | negative | a `pub fn` must list `Fs.write` |
| [conformance: files-hold-bytes](../../../conformance/14-standard-library/files-hold-bytes.kav) | basic | positive | any bytes written and read back |
| [conformance: fs-write-text-replaces-the-whole-file](../../../conformance/14-standard-library/fs-write-text-replaces-the-whole-file.kav) | edges | positive | the whole file is replaced |
| [recipes-save-a-high-score](recipes-save-a-high-score.kav) | recipes | positive | a score saved as four bytes and read back |
| [stages-wrong-half.cases.toml](../stages-wrong-half.cases.toml), row `std.fs.write_bytes` | stages | negative | a function that lists only `Fs.read` is refused at check |
| [stages-outside-folder.cases.toml](../stages-outside-folder.cases.toml), row `std.fs.write_bytes` | stages | failure | inside `uses Fs(folder)` a constant path outside compiles, and is `Denied` only when it runs |
| [stages-fake-disk.cases.toml](../stages-fake-disk.cases.toml), row `std.fs.write_bytes` | stages | positive | under `kavach test` with `Fs = fake`, on a disk in memory |
