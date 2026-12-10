# std.fs.create_writer

`fs.create_writer(path) -> FileWriter ! FsError` gives a new, empty file to write piece by piece: `w.write(data)` adds `Bytes`, `w.write_text(text)` adds text, and `w.finish(sync: false) -> Int` writes what is gathered, closes the file and gives how many bytes it holds. It needs `Fs.write` ([spec 14.3, Writing a file piece by piece](../../../../docs/spec/14-standard-library/03-fs.md#writing-a-file-piece-by-piece)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-export-rows](basic-export-rows.kav) | basic | positive | an export written piece by piece |
| [forms-named-arguments.cases.toml](../forms-named-arguments.cases.toml) | forms | positive, 1 row | every argument by name: row `create_writer` |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 4 rows | `Bytes` with `write`, text with `write_text`, both, a text's bytes |
| n/a | types | | it takes paths and plain values of fixed types; it has no type parameter |
| [nest-writer-passed-on](nest-writer-passed-on.kav) | nest | positive | the writer passed straight into a function |
| n/a | chain | | its methods give nothing to chain on but `finish`'s count, used in `basic` and `nest` |
| [places-in-a-helper.cases.toml](../places-in-a-helper.cases.toml) | places | positive, 1 row | in a helper that passes its error on with `try`: row `create_writer` |
| [mix-in-a-for-loop.cases.toml](../mix-in-a-for-loop.cases.toml) | mix | positive, 1 row | for each of two files, in a `for` loop: row `create_writer` |
| [mix-continue-in-a-range-loop](mix-continue-in-a-range-loop.kav) | mix | positive | lines for the odd numbers of a range, `continue` for the even |
| [mix-catch-each-error.cases.toml](../mix-catch-each-error.cases.toml) | mix | positive, 1 row | in a helper with `try`, caught in `main`, the `FsError` variant named in a `match` arm with a guard: row `create-writer-finished` |
| [mix-in-a-spawned-task.cases.toml](../mix-in-a-spawned-task.cases.toml) | mix | positive, 1 row | in a spawned task, printed after `.wait()`: row `create_writer` |
| [edges-finish-with-nothing-written](edges-finish-with-nothing-written.kav) | edges | positive | nothing written: 0 bytes, an empty file |
| [edges-finish-twice](edges-finish-twice.kav) | edges | positive | `finish` again gives the same count |
| [conformance: fs-writer-empties-a-file-already-there](../../../conformance/14-standard-library/fs-writer-empties-a-file-already-there.kav) | edges | positive | a file already there is emptied |
| [misuse-text-to-write](misuse-text-to-write.kav) | misuse | negative | text given to `write` |
| [conformance: fs-writer-needs-fs-write](../../../conformance/14-standard-library/fs-writer-needs-fs-write.kav) | misuse | negative | it needs `Fs.write` |
| [conformance: files-are-written-piece-by-piece](../../../conformance/14-standard-library/files-are-written-piece-by-piece.kav) | fails | failure | `write` after `finish` fails; a writer let go unfinished deletes its file |
| [conformance: fs-writer-stays-inside-its-folder](../../../conformance/14-standard-library/fs-writer-stays-inside-its-folder.kav) | fails | failure | outside `uses Fs("…")` it is `Denied` |
| [recipes-save-an-upload-safely](recipes-save-an-upload-safely.kav) | recipes | positive | pieces written to `.part`, synced, renamed |
| [recipes-export-sales-as-csv](recipes-export-sales-as-csv.kav) | recipes | positive | a CSV export written row by row; its byte count and lines read back |
| [recipes-a-bad-row-leaves-no-file](recipes-a-bad-row-leaves-no-file.kav) | recipes | positive | an export that returns before `finish` leaves no file |
| [stages-wrong-half.cases.toml](../stages-wrong-half.cases.toml), row `std.fs.create_writer` | stages | negative | a function that lists only `Fs.read` is refused at check |
| [stages-outside-folder.cases.toml](../stages-outside-folder.cases.toml), row `std.fs.create_writer` | stages | failure | inside `uses Fs(folder)` a constant path outside compiles, and is `Denied` only when it runs |
| [stages-fake-disk.cases.toml](../stages-fake-disk.cases.toml), row `std.fs.create_writer` | stages | positive | under `kavach test` with `Fs = fake`, on a disk in memory |
