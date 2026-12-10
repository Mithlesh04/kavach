# std.fs.watch

`fs.watch(path) -> Watcher ! FsError` watches a file, or a folder and everything in it: `w.poll()` gives the changes since the last call without waiting, `w.next()` waits for the next one (`none` once closed), and `w.close()` stops. It needs `Fs.read` ([spec 14.3, Watching for changes](../../../../docs/spec/14-standard-library/03-fs.md#watching-for-changes)). When a change arrives depends on the system, so these cases only check what holds when nothing changes; the conformance tests wait for real changes.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-nothing-changed-yet](basic-nothing-changed-yet.kav) | basic | positive | nothing changed: `poll()` is `[]` |
| [forms-named-arguments.cases.toml](../forms-named-arguments.cases.toml) | forms | positive, 1 row | every argument by name: row `watch` |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 3 rows | a folder, a folder inside a folder, a file |
| n/a | types | | it takes paths and plain values of fixed types; it has no type parameter |
| [nest-watcher-passed-on](nest-watcher-passed-on.kav) | nest | positive | the watcher passed straight into a function |
| [chain-poll-is-empty](chain-poll-is-empty.kav) | chain | positive | `watch`, `poll`, `is_empty` |
| [places-in-a-helper.cases.toml](../places-in-a-helper.cases.toml) | places | positive, 1 row | in a helper that passes its error on with `try`: row `watch` |
| [mix-in-a-for-loop.cases.toml](../mix-in-a-for-loop.cases.toml) | mix | positive, 1 row | for each of two files, in a `for` loop: row `watch` |
| [mix-catch-each-error.cases.toml](../mix-catch-each-error.cases.toml) | mix | positive, 1 row | in a helper with `try`, caught in `main`, the `FsError` variant named in a `match` arm with a guard: row `watch-missing` |
| [mix-in-a-spawned-task.cases.toml](../mix-in-a-spawned-task.cases.toml) | mix | positive, 1 row | in a spawned task, printed after `.wait()`: row `watch` |
| [edges-closed-watcher](edges-closed-watcher.kav) | edges | positive | `next()` after `close()` is `none` |
| [conformance: fs-watch-hears-a-removed-file](../../../conformance/14-standard-library/fs-watch-hears-a-removed-file.kav) | edges | positive | a change is heard once, with its last kind |
| [conformance: fs-watch-sees-no-changes-under-test](../../../conformance/14-standard-library/fs-watch-sees-no-changes-under-test.kav) | edges | positive | the fake disk of `kavach test` has no changes |
| [misuse-error-not-handled](misuse-error-not-handled.kav) | misuse | negative | the error must be handled |
| [conformance: watching-files-needs-fs-read](../../../conformance/14-standard-library/watching-files-needs-fs-read.kav) | misuse | negative | it needs `Fs.read` |
| [conformance: fs-watch-a-missing-path-is-not-found](../../../conformance/14-standard-library/fs-watch-a-missing-path-is-not-found.kav) | fails | failure | a missing path is `NotFound` |
| [recipes-reload-only-what-changed](recipes-reload-only-what-changed.kav) | recipes | positive | a frame loop reloads only what changed |
| [recipes-stop-when-closed](recipes-stop-when-closed.kav) | recipes | positive | a `next()` loop ends at once on a closed watcher |
| [recipes-watch-the-folders-that-exist](recipes-watch-the-folders-that-exist.kav) | recipes | positive | a folder that isn't there reported as not found |
| [stages-wrong-half.cases.toml](../stages-wrong-half.cases.toml), row `std.fs.watch` | stages | negative | a function that lists only `Fs.write` is refused at check |
| [stages-outside-folder.cases.toml](../stages-outside-folder.cases.toml), row `std.fs.watch` | stages | failure | inside `uses Fs(folder)` a constant path outside compiles, and is `Denied` only when it runs |
| [stages-fake-disk-sees-no-changes](stages-fake-disk-sees-no-changes.kav) | stages | positive | Under kavach test the files are the fake disk's, and a watcher of it sees no changes, even after the test writes: poll is empty and next gives none at once. |
