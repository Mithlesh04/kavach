# std.fs.append_text

`fs.append_text(path, text) ! FsError` adds `text` to the end of a file, creating the file if needed. It needs `Fs.write` ([spec 14.3](../../../../docs/spec/14-standard-library/03-fs.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-keep-a-log](basic-keep-a-log.kav) | basic | positive | entries added one after another |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 4 rows | the text as a literal, a variable, an expression and a call's result |
| n/a | nest | | it gives no value, so it can't sit inside another expression |
| n/a | chain | | it gives no value to chain on |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 3 rows | empty text, an empty file, Unicode split in two |
| [fails-on-a-folder](fails-on-a-folder.kav) | fails | failure | a folder is `IsFolder` |
| [misuse-only-fs-read](misuse-only-fs-read.kav) | misuse | negative | `Fs.read` doesn't allow appending |
| [conformance: fs-append-creates-a-missing-file](../../../conformance/14-standard-library/fs-append-creates-a-missing-file.kav) | edges | positive | a missing file is created |
| [recipes-record-orders-in-a-log](recipes-record-orders-in-a-log.kav) | recipes | positive | orders added to a CSV log as they come |
| [stages-wrong-half.cases.toml](../stages-wrong-half.cases.toml), row `std.fs.append_text` | stages | negative | a function that lists only `Fs.read` is refused at check |
| [stages-outside-folder.cases.toml](../stages-outside-folder.cases.toml), row `std.fs.append_text` | stages | failure | inside `uses Fs(folder)` a constant path outside compiles, and is `Denied` only when it runs |
| [stages-fake-disk.cases.toml](../stages-fake-disk.cases.toml), row `std.fs.append_text` | stages | positive | under `kavach test` with `Fs = fake`, on a disk in memory |
