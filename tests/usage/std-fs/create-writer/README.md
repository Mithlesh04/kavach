# std.fs.create_writer

`fs.create_writer(path) -> FileWriter ! FsError` gives a new, empty file to write piece by piece: `w.write(data)` adds `Bytes`, `w.write_text(text)` adds text, and `w.finish(sync: false) -> Int` writes what is gathered, closes the file and gives how many bytes it holds. It needs `Fs.write` ([spec 14.3, Writing a file piece by piece](../../../../docs/spec/14-standard-library/03-fs.md#writing-a-file-piece-by-piece)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-export-rows](basic-export-rows.kav) | basic | positive | an export written piece by piece |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 4 rows | `Bytes` with `write`, text with `write_text`, both, a text's bytes |
| [nest-writer-passed-on](nest-writer-passed-on.kav) | nest | positive | the writer passed straight into a function |
| n/a | chain | | its methods give nothing to chain on but `finish`'s count, used in `basic` and `nest` |
| [edges-finish-with-nothing-written](edges-finish-with-nothing-written.kav) | edges | positive | nothing written: 0 bytes, an empty file |
| [edges-finish-twice](edges-finish-twice.kav) | edges | positive | `finish` again gives the same count |
| [misuse-text-to-write](misuse-text-to-write.kav) | misuse | negative | text given to `write` |
| [conformance: files-are-written-piece-by-piece](../../../conformance/14-standard-library/files-are-written-piece-by-piece.kav) | fails | failure | `write` after `finish` fails; a writer let go unfinished deletes its file |
| [conformance: fs-writer-empties-a-file-already-there](../../../conformance/14-standard-library/fs-writer-empties-a-file-already-there.kav) | edges | positive | a file already there is emptied |
| [conformance: fs-writer-needs-fs-write](../../../conformance/14-standard-library/fs-writer-needs-fs-write.kav) | misuse | negative | it needs `Fs.write` |
| [conformance: fs-writer-stays-inside-its-folder](../../../conformance/14-standard-library/fs-writer-stays-inside-its-folder.kav) | fails | failure | outside `uses Fs("…")` it is `Denied` |
| [recipes-save-an-upload-safely](recipes-save-an-upload-safely.kav) | recipes | positive | pieces written to `.part`, synced, renamed |
| [stages-wrong-half.cases.toml](../stages-wrong-half.cases.toml), row `std.fs.create_writer` | stages | negative | a function that lists only `Fs.read` is refused at check |
| [stages-outside-folder.cases.toml](../stages-outside-folder.cases.toml), row `std.fs.create_writer` | stages | failure | inside `uses Fs(folder)` a constant path outside compiles, and is `Denied` only when it runs |
| [stages-fake-disk.cases.toml](../stages-fake-disk.cases.toml), row `std.fs.create_writer` | stages | positive | under `kavach test` with `Fs = fake`, on a disk in memory |
