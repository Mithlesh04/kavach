# std.system.bios

`system.bios() -> Bios` gives `Bios(maker:, version:, date:)`: the firmware, on Windows and Linux. It needs `System` ([spec 14.25](../../../../docs/spec/14-standard-library/25-system.md#every-part-of-the-machine)). The spec doesn't say what type `date` is (see the group README), so no case uses it.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-read-the-firmware](basic-read-the-firmware.kav) | basic | positive | returned from a `pub fn` with `uses System` |
| n/a | forms | | it takes no arguments: one way to call it |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| n/a | inputs | | it takes no arguments |
| n/a | types | | it takes nothing and gives a value of one fixed type; it has no type parameter |
| [nest-passed-to-a-label](nest-passed-to-a-label.kav) | nest | positive | the version passed to a function |
| [chain-maker-in-capitals](chain-maker-in-capitals.kav) | chain | positive | `maker.upper()` |
| [places-in-a-spawned-task.cases.toml](../places-in-a-spawned-task.cases.toml) | places | positive, 1 row | read in a helper a spawned task runs: row `bios` |
| [mix-in-a-record.cases.toml](../mix-in-a-record.cases.toml) | mix | positive, 1 row | checked into an anonymous record's field: row `bios` |
| n/a | edges | | no argument to push to an edge |
| [misuse-needs-system](misuse-needs-system.kav) | misuse | negative | `uses Console` doesn't allow it |
| n/a | fails | | nothing here fails: what a system doesn't say comes back as `""`, 0 or an empty list (14.25) |
| [recipes-firmware-line](recipes-firmware-line.kav) | recipes | positive | a support line, "unknown" for what isn't told |
| [stages-test-needs-uses.cases.toml](../stages-test-needs-uses.cases.toml), row `std.system.bios` | stages | negative | `main` has every capability; a `test` block without `uses` is refused at check |
