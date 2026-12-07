# std.fs.list

`fs.list(folder) -> [String] ! FsError` gives the names in a folder, files and folders alike, sorted. It needs `Fs.read` ([spec 14.3](../../../../docs/spec/14-standard-library/03-fs.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-list-saved-games](basic-list-saved-games.kav) | basic | positive | names come sorted |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 4 rows | the folder as a literal, a variable, an expression and a call's result |
| [nest-how-many-files](nest-how-many-files.kav) | nest | positive | the list used inside a comparison |
| [chain-filter-and-join](chain-filter-and-join.kav) | chain | positive | names filtered and joined |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | an empty folder, an empty file, a Unicode name, a name without an ending |
| [misuse-pub-fn-without-fs-read](misuse-pub-fn-without-fs-read.kav) | misuse | negative | a `pub fn` must list `Fs.read` |
| [conformance: fs-list-gives-sorted-names](../../../conformance/14-standard-library/fs-list-gives-sorted-names.kav) | edges | failure | an empty folder is `[]`; a missing one is `NotFound` |
| [conformance: fs-a-folder-is-not-a-file](../../../conformance/14-standard-library/fs-a-folder-is-not-a-file.kav) | fails | failure | listing a file is refused |
| [recipes-size-of-a-folder](recipes-size-of-a-folder.kav) | recipes | positive | the sizes of a folder's files added up |
| [stages-wrong-half.cases.toml](../stages-wrong-half.cases.toml), row `std.fs.list` | stages | negative | a function that lists only `Fs.write` is refused at check |
| [stages-outside-folder.cases.toml](../stages-outside-folder.cases.toml), row `std.fs.list` | stages | failure | inside `uses Fs(folder)` a constant path outside compiles, and is `Denied` only when it runs |
| [stages-fake-disk.cases.toml](../stages-fake-disk.cases.toml), row `std.fs.list` | stages | positive | under `kavach test` with `Fs = fake`, on a disk in memory |
