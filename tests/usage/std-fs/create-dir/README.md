# std.fs.create_dir

`fs.create_dir(path) ! FsError` creates a folder and any missing parents. It needs `Fs.write` ([spec 14.3](../../../../docs/spec/14-standard-library/03-fs.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-make-an-output-folder](basic-make-an-output-folder.kav) | basic | positive | a folder made |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 4 rows | the path as a literal, a variable, an expression and a call's result |
| n/a | nest | | it gives no value, so it can't sit inside another expression |
| n/a | chain | | it gives no value to chain on |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | a Unicode name, a space, six levels at once, a dot |
| [fails-outside-its-folder](fails-outside-its-folder.kav) | fails | failure | outside `uses Fs("…")` it is `Denied` |
| [misuse-only-fs-read](misuse-only-fs-read.kav) | misuse | negative | `Fs.read` doesn't allow it |
| [conformance: fs-create-dir-makes-missing-parents](../../../conformance/14-standard-library/fs-create-dir-makes-missing-parents.kav) | edges | positive | missing parents are made |
| n/a | edges | | a folder that is already there, and a path where a file is: the spec doesn't say (open questions) |
| [recipes-make-a-folder-per-month](recipes-make-a-folder-per-month.kav) | recipes | positive | a folder per month, parents made on the way |
| [stages-wrong-half.cases.toml](../stages-wrong-half.cases.toml), row `std.fs.create_dir` | stages | negative | a function that lists only `Fs.read` is refused at check |
| [stages-fake-disk.cases.toml](../stages-fake-disk.cases.toml), row `std.fs.create_dir` | stages | positive | under `kavach test` with `Fs = fake`, on a disk in memory |
