# std.fs.read_text

`fs.read_text(path) -> String ! FsError` gives a file's whole text, which must be UTF-8. It needs `Fs.read` ([spec 14.3](../../../../docs/spec/14-standard-library/03-fs.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-read-a-saved-note](basic-read-a-saved-note.kav) | basic | positive | a saved note is read back whole |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 4 rows | the path as a literal, a variable, an expression and a call's result |
| [nest-length-of-the-text](nest-length-of-the-text.kav) | nest | positive | the text used inside a larger expression |
| [chain-split-trim-join](chain-split-trim-join.kav) | chain | positive | the text feeds split, map and join |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | empty, one character, Unicode, spaces kept |
| [misuse-pub-fn-without-fs-read](misuse-pub-fn-without-fs-read.kav) | misuse | negative | a `pub fn` must list `Fs.read` |
| [misuse-error-not-handled](misuse-error-not-handled.kav) | misuse | negative | the error must be handled |
| [conformance: fs-read-text-refuses-text-that-is-not-utf8](../../../conformance/14-standard-library/fs-read-text-refuses-text-that-is-not-utf8.kav) | fails | failure | text that isn't UTF-8 is `NotText` |
| [conformance: missing-files-are-errors](../../../conformance/14-standard-library/missing-files-are-errors.kav) | fails | failure | a missing file is `NotFound` |
| [conformance: fs-errors-name-folders](../../../conformance/14-standard-library/fs-errors-name-folders.kav) | fails | failure | a folder is `IsFolder` |
| [conformance: file-access-stays-inside-its-folder](../../../conformance/08-capabilities/file-access-stays-inside-its-folder.kav) | fails | failure | outside `uses Fs("…")` it is `Denied` |
| [recipes-load-settings-or-defaults](recipes-load-settings-or-defaults.kav) | recipes | positive | settings read, or defaults when the file is missing |
| [stages-wrong-half.cases.toml](../stages-wrong-half.cases.toml), row `std.fs.read_text` | stages | negative | a function that lists only `Fs.write` is refused at check |
| [stages-outside-folder.cases.toml](../stages-outside-folder.cases.toml), row `std.fs.read_text` | stages | failure | inside `uses Fs(folder)` a constant path outside compiles, and is `Denied` only when it runs |
| [stages-fake-disk.cases.toml](../stages-fake-disk.cases.toml), row `std.fs.read_text` | stages | positive | under `kavach test` with `Fs = fake`, on a disk in memory |
