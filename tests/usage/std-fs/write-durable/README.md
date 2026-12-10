# std.fs.write_durable

`fs.write_durable(path, data) ! FsError` replaces a file atomically, like `write_bytes`, and forces it to the disk (`fsync` on the file, then its folder) before it returns. It needs `Fs.write` ([spec 14.3](../../../../docs/spec/14-standard-library/03-fs.md)). That the data survives a power cut can't be checked by a program that runs to its end; the cases check what it writes.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-save-a-ledger-entry](basic-save-a-ledger-entry.kav) | basic | positive | bytes saved and read back |
| [forms-named-arguments.cases.toml](../forms-named-arguments.cases.toml) | forms | positive, 1 row | every argument by name: row `write_durable` |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 4 rows | a literal, a variable, a call's result, joined bytes |
| n/a | types | | it takes paths and plain values of fixed types; it has no type parameter |
| n/a | nest | | it gives no value, so it can't sit inside another expression |
| n/a | chain | | it gives no value to chain on |
| [places-in-a-helper.cases.toml](../places-in-a-helper.cases.toml) | places | positive, 1 row | in a helper that passes its error on with `try`: row `write_durable` |
| [mix-in-a-for-loop.cases.toml](../mix-in-a-for-loop.cases.toml) | mix | positive, 1 row | for each of two files, in a `for` loop: row `write_durable` |
| [mix-require-on-the-score](mix-require-on-the-score.kav) | mix | positive | in a function with a `require`, in a `for` loop |
| [mix-in-a-spawned-task.cases.toml](../mix-in-a-spawned-task.cases.toml) | mix | positive, 1 row | in a spawned task, printed after `.wait()`: row `write_durable` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 3 rows | no bytes, one byte, a shorter file over a longer one |
| [misuse-only-fs-read](misuse-only-fs-read.kav) | misuse | negative | `Fs.read` doesn't allow it |
| [conformance: durable-writes-force-the-disk](../../../conformance/14-standard-library/durable-writes-force-the-disk.kav) | fails | failure | outside `uses Fs("…")` it is `Denied` |
| [recipes-keep-a-counter-on-disk](recipes-keep-a-counter-on-disk.kav) | recipes | positive | an invoice counter that survives a power cut |
| [recipes-resume-after-the-last-order](recipes-resume-after-the-last-order.kav) | recipes | positive | the last finished order forced to the disk, to resume from |
| [recipes-save-settings-from-a-dict](recipes-save-settings-from-a-dict.kav) | recipes | positive | a settings dict saved as key=value lines and loaded back |
| [stages-wrong-half.cases.toml](../stages-wrong-half.cases.toml), row `std.fs.write_durable` | stages | negative | a function that lists only `Fs.read` is refused at check |
| [stages-outside-folder.cases.toml](../stages-outside-folder.cases.toml), row `std.fs.write_durable` | stages | failure | inside `uses Fs(folder)` a constant path outside compiles, and is `Denied` only when it runs |
| [stages-fake-disk.cases.toml](../stages-fake-disk.cases.toml), row `std.fs.write_durable` | stages | positive | under `kavach test` with `Fs = fake`, on a disk in memory |
