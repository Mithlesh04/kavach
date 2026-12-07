# std.fs.read_bytes

`fs.read_bytes(path) -> Bytes ! FsError` gives a file's contents as `Bytes` ([2.13](../../../../docs/spec/02-types/13-bytes.md)), whatever they hold: a file that isn't UTF-8 is still read. It needs `Fs.read` ([spec 14.3](../../../../docs/spec/14-standard-library/03-fs.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-read-a-text-file-as-bytes](basic-read-a-text-file-as-bytes.kav) | basic | positive | a text file read as its UTF-8 bytes |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 3 rows | the path as a literal, a variable and a call's result |
| [nest-count-the-bytes](nest-count-the-bytes.kav) | nest | positive | the bytes used inside a comparison |
| [chain-bytes-to-upper-text](chain-bytes-to-upper-text.kav) | chain | positive | bytes to text to capitals |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | empty, one byte, 0 and 255, not UTF-8 |
| [misuse-pub-fn-without-fs-read](misuse-pub-fn-without-fs-read.kav) | misuse | negative | a `pub fn` must list `Fs.read` |
| [conformance: files-hold-bytes](../../../conformance/14-standard-library/files-hold-bytes.kav) | basic | positive | bytes written and read back |
| [conformance: fs-missing-paths-are-not-found](../../../conformance/14-standard-library/fs-missing-paths-are-not-found.kav) | fails | failure | a missing file is `NotFound` |
| [conformance: fs-a-folder-is-not-a-file](../../../conformance/14-standard-library/fs-a-folder-is-not-a-file.kav) | fails | failure | a folder is refused |
| [recipes-tell-a-picture-by-its-first-bytes](recipes-tell-a-picture-by-its-first-bytes.kav) | recipes | positive | a file's kind told from its first bytes |
| [stages-wrong-half.cases.toml](../stages-wrong-half.cases.toml), row `std.fs.read_bytes` | stages | negative | a function that lists only `Fs.write` is refused at check |
| [stages-outside-folder.cases.toml](../stages-outside-folder.cases.toml), row `std.fs.read_bytes` | stages | failure | inside `uses Fs(folder)` a constant path outside compiles, and is `Denied` only when it runs |
| [stages-fake-disk.cases.toml](../stages-fake-disk.cases.toml), row `std.fs.read_bytes` | stages | positive | under `kavach test` with `Fs = fake`, on a disk in memory |
