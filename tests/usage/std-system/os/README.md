# std.system.os

`system.os() -> Os` gives `Os(name:, version:)`: `"windows"`, `"linux"`, `"macos"` or another system's name, and its version as the system writes it. It needs no capability ([spec 14.25](../../../../docs/spec/14-standard-library/25-system.md)). The version is the machine's, so no case prints it.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-names-the-system](basic-names-the-system.kav) | basic | positive | the name is `linux` on Linux, from a `pub fn` with no `uses` |
| [conformance: system-says-what-machine-it-is](../../../conformance/14-standard-library/system-says-what-machine-it-is.kav) | basic | positive | the name is one of the three systems |
| n/a | forms | | it takes no arguments: one way to call it |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| n/a | inputs | | it takes no arguments |
| n/a | types | | it takes nothing and gives a value of one fixed type; it has no type parameter |
| [nest-name-in-a-header](nest-name-in-a-header.kav) | nest | positive | the name inside a text template |
| [chain-name-in-capitals](chain-name-in-capitals.kav) | chain | positive | `system.os().name.upper()` |
| [places-in-a-spawned-task.cases.toml](../places-in-a-spawned-task.cases.toml) | places | positive, 1 row | read in a helper a spawned task runs: row `os` |
| [mix-in-a-record.cases.toml](../mix-in-a-record.cases.toml) | mix | positive, 1 row | checked into an anonymous record's field: row `os` |
| n/a | edges | | no argument to push to an edge; the values are the machine's |
| [misuse-no-kind-field](misuse-no-kind-field.kav) | misuse | negative | an `Os` has no `kind` field |
| n/a | fails | | nothing here fails: what a system doesn't say comes back as `""`, 0 or an empty list (14.25) |
| [recipes-config-folder-per-system](recipes-config-folder-per-system.kav) | recipes | positive | the settings folder chosen from the system's name |
| [stages-free-in-a-test.cases.toml](../stages-free-in-a-test.cases.toml), row `std.system.os` | stages | positive | free to read, so a `test` block given no capability may call it |
