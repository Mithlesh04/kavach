# std.fs.create_dir

`fs.create_dir(path) ! FsError` creates a folder and any missing parents. It needs `Fs.write` ([spec 14.3](../../../../docs/spec/14-standard-library/03-fs.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-make-an-output-folder](basic-make-an-output-folder.kav) | basic | positive | a folder made |
| [forms-named-arguments.cases.toml](../forms-named-arguments.cases.toml) | forms | positive, 1 row | every argument by name: row `create_dir` |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 4 rows | the path as a literal, a variable, an expression and a call's result |
| n/a | types | | it takes paths and plain values of fixed types; it has no type parameter |
| n/a | nest | | it gives no value, so it can't sit inside another expression |
| n/a | chain | | it gives no value to chain on |
| [places-in-a-helper.cases.toml](../places-in-a-helper.cases.toml) | places | positive, 1 row | in a helper that passes its error on with `try`: row `create_dir` |
| [mix-in-a-for-loop.cases.toml](../mix-in-a-for-loop.cases.toml) | mix | positive, 1 row | for each of two files, in a `for` loop: row `create_dir` |
| [mix-for-over-a-range](mix-for-over-a-range.kav) | mix | positive | a folder for each number of a range, twice, with no error |
| [mix-in-a-spawned-task.cases.toml](../mix-in-a-spawned-task.cases.toml) | mix | positive, 1 row | in a spawned task, printed after `.wait()`: row `create_dir` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | a Unicode name, a space, six levels at once, a dot |
| [conformance: fs-create-dir-makes-missing-parents](../../../conformance/14-standard-library/fs-create-dir-makes-missing-parents.kav) | edges | positive | missing parents are made |
| n/a | edges | | a folder that is already there, and a path where a file is: the spec doesn't say (open questions) |
| [misuse-only-fs-read](misuse-only-fs-read.kav) | misuse | negative | `Fs.read` doesn't allow it |
| [fails-outside-its-folder](fails-outside-its-folder.kav) | fails | failure | outside `uses Fs("…")` it is `Denied` |
| [recipes-make-a-folder-per-month](recipes-make-a-folder-per-month.kav) | recipes | positive | a folder per month, parents made on the way |
| [recipes-project-skeleton](recipes-project-skeleton.kav) | recipes | positive | a project's folders made from one list; one named again is no error |
| [recipes-sort-an-inbox-by-kind](recipes-sort-an-inbox-by-kind.kav) | recipes | positive | inbox files moved into a folder per extension, made when needed |
| [stages-wrong-half.cases.toml](../stages-wrong-half.cases.toml), row `std.fs.create_dir` | stages | negative | a function that lists only `Fs.read` is refused at check |
| [stages-fake-disk.cases.toml](../stages-fake-disk.cases.toml), row `std.fs.create_dir` | stages | positive | under `kavach test` with `Fs = fake`, on a disk in memory |
