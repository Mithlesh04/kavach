# std.system.disks

`system.disks() -> [Disk]` lists each physical drive: `Disk(name:, model:, size:, kind:, removable:)`, `kind` a `DiskKind` (`Ssd`, `Hdd`, `Usb`, `Other`). Windows and Linux. It needs `System` ([spec 14.25](../../../../docs/spec/14-standard-library/25-system.md#every-part-of-the-machine)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-removable-drives](basic-removable-drives.kav) | basic | positive | the removable drives are a part of the list |
| [conformance: system-part-kinds-are-closed-unions](../../../conformance/14-standard-library/system-part-kinds-are-closed-unions.kav) | basic | positive | every `DiskKind` |
| n/a | forms | | it takes no arguments: one way to call it |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| n/a | inputs | | it takes no arguments |
| n/a | types | | it takes nothing and gives a value of one fixed type; it has no type parameter |
| [nest-kind-in-a-match](nest-kind-in-a-match.kav) | nest | positive | the kind matched inside a lambda |
| [chain-sizes-of-removable](chain-sizes-of-removable.kav) | chain | positive | filtered, mapped and checked |
| [places-in-a-spawned-task.cases.toml](../places-in-a-spawned-task.cases.toml) | places | positive, 1 row | read in a helper a spawned task runs: row `disks` |
| [mix-in-a-record.cases.toml](../mix-in-a-record.cases.toml) | mix | positive, 1 row | checked into an anonymous record's field: row `disks` |
| n/a | edges | | no argument to push to an edge |
| [misuse-kind-is-not-text](misuse-kind-is-not-text.kav) | misuse | negative | a `DiskKind` compared with text |
| n/a | fails | | nothing here fails: what a system doesn't say comes back as `""`, 0 or an empty list (14.25) |
| [recipes-pick-a-cache-disk](recipes-pick-a-cache-disk.kav) | recipes | positive | the first fixed SSD, or none |
| [stages-test-needs-uses.cases.toml](../stages-test-needs-uses.cases.toml), row `std.system.disks` | stages | negative | `main` has every capability; a `test` block without `uses` is refused at check |
