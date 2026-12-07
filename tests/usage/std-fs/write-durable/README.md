# std.fs.write_durable

`fs.write_durable(path, data) ! FsError` replaces a file atomically, like `write_bytes`, and forces it to the disk (`fsync` on the file, then its folder) before it returns. It needs `Fs.write` ([spec 14.3](../../../../docs/spec/14-standard-library/03-fs.md)). That the data survives a power cut can't be checked by a program that runs to its end; the cases check what it writes.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-save-a-ledger-entry](basic-save-a-ledger-entry.kav) | basic | positive | bytes saved and read back |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 4 rows | a literal, a variable, a call's result, joined bytes |
| n/a | nest | | it gives no value, so it can't sit inside another expression |
| n/a | chain | | it gives no value to chain on |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 3 rows | no bytes, one byte, a shorter file over a longer one |
| [misuse-only-fs-read](misuse-only-fs-read.kav) | misuse | negative | `Fs.read` doesn't allow it |
| [conformance: durable-writes-force-the-disk](../../../conformance/14-standard-library/durable-writes-force-the-disk.kav) | fails | failure | outside `uses Fs("…")` it is `Denied` |
| [recipes-keep-a-counter-on-disk](recipes-keep-a-counter-on-disk.kav) | recipes | positive | an invoice counter that survives a power cut |
| [stages-wrong-half.cases.toml](../stages-wrong-half.cases.toml), row `std.fs.write_durable` | stages | negative | a function that lists only `Fs.read` is refused at check |
| [stages-outside-folder.cases.toml](../stages-outside-folder.cases.toml), row `std.fs.write_durable` | stages | failure | inside `uses Fs(folder)` a constant path outside compiles, and is `Denied` only when it runs |
| [stages-fake-disk.cases.toml](../stages-fake-disk.cases.toml), row `std.fs.write_durable` | stages | positive | under `kavach test` with `Fs = fake`, on a disk in memory |
