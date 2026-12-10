# std.fs.set_permissions

`fs.set_permissions(path, mode) ! FsError` sets a file's Unix permission bits, written in octal (`0o644`, `0o755`); a mode outside `0o0` to `0o7777` fails. Windows keeps only the owner's write bit, so the cases that read the bits back run on Linux and macOS. It needs `Fs.write` ([spec 14.3, File details and permissions](../../../../docs/spec/14-standard-library/03-fs.md#file-details-and-permissions)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-make-a-script-runnable](basic-make-a-script-runnable.kav) | basic | positive | `0o755` set and read back |
| [forms-named-arguments.cases.toml](../forms-named-arguments.cases.toml) | forms | positive, 1 row | every argument by name: row `set_permissions` |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 5 rows | the mode in octal, in decimal, a variable, an expression, a call |
| n/a | types | | it takes paths and plain values of fixed types; it has no type parameter |
| n/a | nest | | it gives no value, so it can't sit inside another expression |
| n/a | chain | | it gives no value to chain on |
| [places-in-a-helper.cases.toml](../places-in-a-helper.cases.toml) | places | positive, 1 row | in a helper that passes its error on with `try`: row `set_permissions` |
| [mix-in-a-for-loop.cases.toml](../mix-in-a-for-loop.cases.toml) | mix | positive, 1 row | for each of two files, in a `for` loop: row `set_permissions` |
| [mix-catch-each-error.cases.toml](../mix-catch-each-error.cases.toml) | mix | positive, 1 row | in a helper with `try`, caught in `main`, the `FsError` variant named in a `match` arm with a guard: row `set-permissions-range` |
| [mix-in-a-spawned-task.cases.toml](../mix-in-a-spawned-task.cases.toml) | mix | positive, 1 row | in a spawned task, printed after `.wait()`: row `set_permissions` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 3 rows | `0o0`, `0o777`, `0o444` |
| [conformance: fs-info-and-permissions](../../../conformance/14-standard-library/fs-info-and-permissions.kav) | edges | failure | `0o10000` fails; `0o444` makes a file read-only on every system |
| [misuse-text-mode](misuse-text-mode.kav) | misuse | negative | the mode written as text |
| [fails.cases.toml](fails.cases.toml) | fails | failure, 2 rows | below `0o0` and past `0o7777` |
| [recipes-make-scripts-runnable](recipes-make-scripts-runnable.kav) | recipes | positive | every `.sh` script made runnable |
| [recipes-modes-by-name](recipes-modes-by-name.kav) | recipes | positive | modes from a dict applied, then named when read back (Linux, macOS) |
| [recipes-refuse-a-mode-with-a-typo](recipes-refuse-a-mode-with-a-typo.kav) | recipes | positive | a mode past 0o7777 reported as refused |
| [stages-wrong-half.cases.toml](../stages-wrong-half.cases.toml), row `std.fs.set_permissions` | stages | negative | a function that lists only `Fs.read` is refused at check |
| [stages-outside-folder.cases.toml](../stages-outside-folder.cases.toml), row `std.fs.set_permissions` | stages | failure | inside `uses Fs(folder)` a constant path outside compiles, and is `Denied` only when it runs |
| [stages-fake-disk-keeps-details.cases.toml](../stages-fake-disk-keeps-details.cases.toml) | stages (fake disk) | positive, 1 row | the disk in memory keeps it, and `info` reads it back |
