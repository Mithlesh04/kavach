# std.fs.exists

`fs.exists(path) -> Bool` says whether a file or folder is there. It never fails: inside a `uses Fs("folder")` a path outside the folder gives `false`. It needs `Fs.read` ([spec 14.3](../../../../docs/spec/14-standard-library/03-fs.md), [8.1](../../../../docs/spec/08-capabilities-and-agents/01-capabilities.md#narrower-file-access)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-check-before-reading](basic-check-before-reading.kav) | basic | positive | `false`, then `true` once written |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 4 rows | the path as a literal, a variable, an expression and a call's result |
| [nest-in-a-condition](nest-in-a-condition.kav) | nest | positive | inside a condition with `and` and `not` |
| n/a | chain | | it gives a `Bool`, which has no methods to chain; its operators are covered by `operators/` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | a folder, a deep folder, a Unicode name, an empty file, inside a missing folder |
| [edges-outside-the-granted-folder](edges-outside-the-granted-folder.kav) | edges | positive | outside `uses Fs.read("…")` it is `false` |
| [misuse-pub-fn-without-fs-read](misuse-pub-fn-without-fs-read.kav) | misuse | negative | a `pub fn` must list `Fs.read` |
| n/a | fails | | it never fails: it gives `false` |
| [conformance: fs-missing-paths-are-not-found](../../../conformance/14-standard-library/fs-missing-paths-are-not-found.kav) | edges | positive | a missing path is `false` |
| [recipes-pick-a-free-file-name](recipes-pick-a-free-file-name.kav) | recipes | positive | the first numbered name not yet taken |
| [stages-wrong-half.cases.toml](../stages-wrong-half.cases.toml), row `std.fs.exists` | stages | negative | a function that lists only `Fs.write` is refused at check |
| [stages-fake-disk.cases.toml](../stages-fake-disk.cases.toml), row `std.fs.exists` | stages | positive | under `kavach test` with `Fs = fake`, on a disk in memory |
| [stages-native-test-not-run-on-the-real-disk](stages-native-test-not-run-on-the-real-disk.kav) | stages | positive | A test that reaches C runs in native code, which reaches no real file: a test that would read the real disk is listed as not run there, and doesn't fail kavach test. |
| [conformance: file-access-stays-inside-its-folder](../../../conformance/08-capabilities/file-access-stays-inside-its-folder.kav) | stages | conformance | outside `uses Fs(folder)`: `false` when it runs |
