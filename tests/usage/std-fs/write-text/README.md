# std.fs.write_text

`fs.write_text(path, text) ! FsError` replaces a file with `text`, atomically: the new text goes to a temporary file that is renamed over the old one. It needs `Fs.write` ([spec 14.3](../../../../docs/spec/14-standard-library/03-fs.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-save-settings](basic-save-settings.kav) | basic | positive | text saved and read back |
| [forms-named-arguments.cases.toml](../forms-named-arguments.cases.toml) | forms | positive, 1 row | every argument by name: row `write_text` |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 5 rows | the text as a literal, a variable, an expression, a call and a method's result |
| n/a | types | | it takes paths and plain values of fixed types; it has no type parameter |
| n/a | nest | | it gives no value, so it can't sit inside another expression |
| n/a | chain | | it gives no value to chain on |
| [places-in-a-helper.cases.toml](../places-in-a-helper.cases.toml) | places | positive, 1 row | in a helper that passes its error on with `try`: row `write_text` |
| [mix-in-a-for-loop.cases.toml](../mix-in-a-for-loop.cases.toml) | mix | positive, 1 row | for each of two files, in a `for` loop: row `write_text` |
| [mix-files-written-by-tasks](mix-files-written-by-tasks.kav) | mix | positive | spawned tasks write files; after every `.wait()`, `fs.list` gives a fixed order |
| [mix-in-a-spawned-task.cases.toml](../mix-in-a-spawned-task.cases.toml) | mix | positive, 1 row | in a spawned task, printed after `.wait()`: row `write_text` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | empty text over a longer one, one character, Unicode, the same text again |
| [conformance: fs-write-text-replaces-the-whole-file](../../../conformance/14-standard-library/fs-write-text-replaces-the-whole-file.kav) | edges | positive | a shorter text leaves nothing of the longer one |
| [conformance: fs-writes-cut-short-are-cleaned-up](../../../conformance/14-standard-library/fs-writes-cut-short-are-cleaned-up.kav) | edges | positive | temporary files of a cut-short write are removed |
| [misuse-pub-fn-without-fs-write](misuse-pub-fn-without-fs-write.kav) | misuse | negative | a `pub fn` must list `Fs.write` |
| [misuse-bytes-for-text](misuse-bytes-for-text.kav) | misuse | negative | `Bytes` where text goes |
| [conformance: reading-files-is-granted-apart](../../../conformance/08-capabilities/reading-files-is-granted-apart.kav) | misuse | negative | `uses Fs.read` can't write |
| [fails-outside-its-folder](fails-outside-its-folder.kav) | fails | failure | outside `uses Fs("…")` it is `Denied` |
| [conformance: fs-a-folder-is-not-a-file](../../../conformance/14-standard-library/fs-a-folder-is-not-a-file.kav) | fails | failure | writing over a folder is refused |
| [recipes-save-a-sales-report](recipes-save-a-sales-report.kav) | recipes | positive | a report worked out and saved |
| [recipes-markdown-sales-report](recipes-markdown-sales-report.kav) | recipes | positive | sales totalled per region and saved as a Markdown table |
| [recipes-saves-leave-no-temporary-files](recipes-saves-leave-no-temporary-files.kav) | recipes | positive | three saves leave only the file, no temporary files |
| [stages-wrong-half.cases.toml](../stages-wrong-half.cases.toml), row `std.fs.write_text` | stages | negative | a function that lists only `Fs.read` is refused at check |
| [stages-outside-folder.cases.toml](../stages-outside-folder.cases.toml), row `std.fs.write_text` | stages | failure | inside `uses Fs(folder)` a constant path outside compiles, and is `Denied` only when it runs |
| [stages-fake-disk.cases.toml](../stages-fake-disk.cases.toml), row `std.fs.write_text` | stages | positive | under `kavach test` with `Fs = fake`, on a disk in memory |
| [stages-native-test-with-the-fake-disk](stages-native-test-with-the-fake-disk.kav) | stages | positive | A test that reaches C runs in native code; given Fs = fake it gets the same disk in memory there, so it runs and passes. |
