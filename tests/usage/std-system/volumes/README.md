# std.system.volumes

`system.volumes() -> [Volume]` lists each mounted volume: `Volume(path:, label:, file_system:, total:, available:, removable:)`, sizes in bytes. Each call reads the machine again. It needs `System` ([spec 14.25](../../../../docs/spec/14-standard-library/25-system.md#every-part-of-the-machine)). Paths and labels are the machine's, so no case prints them.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-removable-volumes](basic-removable-volumes.kav) | basic | positive | the removable volumes are a part of the list |
| n/a | forms | | it takes no arguments: one way to call it |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| n/a | inputs | | it takes no arguments |
| n/a | types | | it takes nothing and gives a value of one fixed type; it has no type parameter |
| [nest-free-space-summed](nest-free-space-summed.kav) | nest | positive | inside a `sum` |
| [chain-space-used](chain-space-used.kav) | chain | positive | used space per volume |
| [places-in-a-spawned-task.cases.toml](../places-in-a-spawned-task.cases.toml) | places | positive, 1 row | read in a helper a spawned task runs: row `volumes` |
| [mix-in-a-record.cases.toml](../mix-in-a-record.cases.toml) | mix | positive, 1 row | checked into an anonymous record's field: row `volumes` |
| n/a | edges | | no argument to push to an edge |
| [misuse-no-free-field](misuse-no-free-field.kav) | misuse | negative | there is no `free` field |
| [conformance: system-volumes-need-system](../../../conformance/14-standard-library/system-volumes-need-system.kav) | misuse | negative | it needs `uses System` |
| n/a | fails | | nothing here fails: what a system doesn't say comes back as `""`, 0 or an empty list (14.25) |
| [recipes-warn-when-nearly-full](recipes-warn-when-nearly-full.kav) | recipes | positive | a warning for each volume under a tenth free |
| [stages-test-needs-uses.cases.toml](../stages-test-needs-uses.cases.toml), row `std.system.volumes` | stages | negative | `main` has every capability; a `test` block without `uses` is refused at check |
