# std.fs.exists

`fs.exists(path) -> Bool` says whether a file or folder is there. It never fails: inside a `uses Fs("folder")` a path outside the folder gives `false`. It needs `Fs.read` ([spec 14.3](../../../../docs/spec/14-standard-library/03-fs.md), [8.1](../../../../docs/spec/08-capabilities-and-agents/01-capabilities.md#narrower-file-access)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-check-before-reading](basic-check-before-reading.kav) | basic | positive | `false`, then `true` once written |
| [forms-named-arguments.cases.toml](../forms-named-arguments.cases.toml) | forms | positive, 1 row | every argument by name: row `exists` |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 4 rows | the path as a literal, a variable, an expression and a call's result |
| n/a | types | | it takes paths and plain values of fixed types; it has no type parameter |
| [nest-in-a-condition](nest-in-a-condition.kav) | nest | positive | inside a condition with `and` and `not` |
| n/a | chain | | it gives a `Bool`, which has no methods to chain; its operators are covered by `operators/` |
| [places-in-a-helper.cases.toml](../places-in-a-helper.cases.toml) | places | positive, 1 row | in a helper that passes its error on with `try`: row `exists` |
| [mix-in-a-for-loop.cases.toml](../mix-in-a-for-loop.cases.toml) | mix | positive, 1 row | for each of two files, in a `for` loop: row `exists` |
| [mix-match-on-a-tuple-of-checks](mix-match-on-a-tuple-of-checks.kav) | mix | positive | two checks in a tuple, matched by tuple patterns |
| [mix-in-a-spawned-task.cases.toml](../mix-in-a-spawned-task.cases.toml) | mix | positive, 1 row | in a spawned task, printed after `.wait()`: row `exists` |
| [mix-in-a-test-block.cases.toml](../mix-in-a-test-block.cases.toml) | mix | positive, 1 row | in a `test` block with `Fs = fake`, after a loop of writes: row `exists-filter` |
| [mix-results-in-a-record.cases.toml](../mix-results-in-a-record.cases.toml) | mix | positive, 1 row | kept in a record's field, inside a list, printed whole and in a template: row `exists` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | a folder, a deep folder, a Unicode name, an empty file, inside a missing folder |
| [edges-outside-the-granted-folder](edges-outside-the-granted-folder.kav) | edges | positive | outside `uses Fs.read("…")` it is `false` |
| [conformance: fs-missing-paths-are-not-found](../../../conformance/14-standard-library/fs-missing-paths-are-not-found.kav) | edges | positive | a missing path is `false` |
| [misuse-pub-fn-without-fs-read](misuse-pub-fn-without-fs-read.kav) | misuse | negative | a `pub fn` must list `Fs.read` |
| n/a | fails | | it never fails: it gives `false` |
| [recipes-pick-a-free-file-name](recipes-pick-a-free-file-name.kav) | recipes | positive | the first numbered name not yet taken |
| [recipes-first-run-makes-settings](recipes-first-run-makes-settings.kav) | recipes | positive | default settings written on the first run, found on the next |
| [recipes-check-required-files](recipes-check-required-files.kav) | recipes | failure | a CI check lists the missing files and ends with code 1 |
| [stages-wrong-half.cases.toml](../stages-wrong-half.cases.toml), row `std.fs.exists` | stages | negative | a function that lists only `Fs.write` is refused at check |
| [stages-fake-disk.cases.toml](../stages-fake-disk.cases.toml), row `std.fs.exists` | stages | positive | under `kavach test` with `Fs = fake`, on a disk in memory |
| [stages-native-test-not-run-on-the-real-disk](stages-native-test-not-run-on-the-real-disk.kav) | stages | positive | A test that reaches C runs in native code, which reaches no real file: a test that would read the real disk is listed as not run there, and doesn't fail kavach test. |
| [conformance: file-access-stays-inside-its-folder](../../../conformance/08-capabilities/file-access-stays-inside-its-folder.kav) | stages | conformance | outside `uses Fs(folder)`: `false` when it runs |
