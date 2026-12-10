# std.fs.read_text

`fs.read_text(path) -> String ! FsError` gives a file's whole text, which must be UTF-8. It needs `Fs.read` ([spec 14.3](../../../../docs/spec/14-standard-library/03-fs.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-read-a-saved-note](basic-read-a-saved-note.kav) | basic | positive | a saved note is read back whole |
| [forms-named-arguments.cases.toml](../forms-named-arguments.cases.toml) | forms | positive, 1 row | every argument by name: row `read_text` |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 4 rows | the path as a literal, a variable, an expression and a call's result |
| n/a | types | | it takes paths and plain values of fixed types; it has no type parameter |
| [nest-length-of-the-text](nest-length-of-the-text.kav) | nest | positive | the text used inside a larger expression |
| [chain-split-trim-join](chain-split-trim-join.kav) | chain | positive | the text feeds split, map and join |
| [places-in-a-helper.cases.toml](../places-in-a-helper.cases.toml) | places | positive, 1 row | in a helper that passes its error on with `try`: row `read_text` |
| [mix-in-a-for-loop.cases.toml](../mix-in-a-for-loop.cases.toml) | mix | positive, 1 row | for each of two files, in a `for` loop: row `read_text` |
| [mix-json-read-back-into-a-record](mix-json-read-back-into-a-record.kav) | mix | positive | JSON written, read back, decoded; an optional field opened with `if let` |
| [mix-dict-of-optional-fallbacks](mix-dict-of-optional-fallbacks.kav) | mix | positive | a `for` over a dict of optional fallbacks, `??` in the `NotFound` arm |
| [mix-catch-each-error.cases.toml](../mix-catch-each-error.cases.toml) | mix | positive, 3 rows | in a helper with `try`, caught in `main`, the `FsError` variant named in a `match` arm with a guard: rows `read-text-missing`, `read-text-folder`, `read-text-not-utf8` |
| [mix-in-a-spawned-task.cases.toml](../mix-in-a-spawned-task.cases.toml) | mix | positive, 1 row | in a spawned task, printed after `.wait()`: row `read_text` |
| [mix-in-a-test-block.cases.toml](../mix-in-a-test-block.cases.toml) | mix | positive, 2 rows | in a `test` block with `Fs = fake`, after a loop of writes: rows `read-text-each`, `read-text-missing` |
| [mix-results-in-a-record.cases.toml](../mix-results-in-a-record.cases.toml) | mix | positive, 1 row | kept in a record's field, inside a list, printed whole and in a template: row `read_text` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | empty, one character, Unicode, spaces kept |
| [misuse-pub-fn-without-fs-read](misuse-pub-fn-without-fs-read.kav) | misuse | negative | a `pub fn` must list `Fs.read` |
| [misuse-error-not-handled](misuse-error-not-handled.kav) | misuse | negative | the error must be handled |
| [conformance: fs-read-text-refuses-text-that-is-not-utf8](../../../conformance/14-standard-library/fs-read-text-refuses-text-that-is-not-utf8.kav) | fails | failure | text that isn't UTF-8 is `NotText` |
| [conformance: missing-files-are-errors](../../../conformance/14-standard-library/missing-files-are-errors.kav) | fails | failure | a missing file is `NotFound` |
| [conformance: fs-errors-name-folders](../../../conformance/14-standard-library/fs-errors-name-folders.kav) | fails | failure | a folder is `IsFolder` |
| [conformance: file-access-stays-inside-its-folder](../../../conformance/08-capabilities/file-access-stays-inside-its-folder.kav) | fails | failure | outside `uses Fs("…")` it is `Denied` |
| [recipes-load-settings-or-defaults](recipes-load-settings-or-defaults.kav) | recipes | positive | settings read, or defaults when the file is missing |
| [recipes-top-three-words](recipes-top-three-words.kav) | recipes | positive | the three most frequent words, ties in alphabetical order |
| [recipes-fill-in-letters](recipes-fill-in-letters.kav) | recipes | positive | a letter template filled in for each customer |
| [stages-wrong-half.cases.toml](../stages-wrong-half.cases.toml), row `std.fs.read_text` | stages | negative | a function that lists only `Fs.write` is refused at check |
| [stages-outside-folder.cases.toml](../stages-outside-folder.cases.toml), row `std.fs.read_text` | stages | failure | inside `uses Fs(folder)` a constant path outside compiles, and is `Denied` only when it runs |
| [stages-fake-disk.cases.toml](../stages-fake-disk.cases.toml), row `std.fs.read_text` | stages | positive | under `kavach test` with `Fs = fake`, on a disk in memory |
