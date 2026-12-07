# std.system.disks

`system.disks() -> [Disk]` lists each physical drive: `Disk(name:, model:, size:, kind:, removable:)`, `kind` a `DiskKind` (`Ssd`, `Hdd`, `Usb`, `Other`). Windows and Linux. It needs `System` ([spec 14.25](../../../../docs/spec/14-standard-library/25-system.md#every-part-of-the-machine)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-removable-drives](basic-removable-drives.kav) | basic | positive | the removable drives are a part of the list |
| n/a | inputs | | it takes no arguments |
| [nest-kind-in-a-match](nest-kind-in-a-match.kav) | nest | positive | the kind matched inside a lambda |
| [chain-sizes-of-removable](chain-sizes-of-removable.kav) | chain | positive | filtered, mapped and checked |
| n/a | edges | | no argument to push to an edge |
| [misuse-kind-is-not-text](misuse-kind-is-not-text.kav) | misuse | negative | a `DiskKind` compared with text |
| [recipes-pick-a-cache-disk](recipes-pick-a-cache-disk.kav) | recipes | positive | the first fixed SSD, or none |
| [conformance: system-part-kinds-are-closed-unions](../../../conformance/14-standard-library/system-part-kinds-are-closed-unions.kav) | basic | positive | every `DiskKind` |
| [stages-test-needs-uses.cases.toml](../stages-test-needs-uses.cases.toml), row `std.system.disks` | stages | negative | `main` has every capability; a `test` block without `uses` is refused at check |
