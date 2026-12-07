# std.system.bios

`system.bios() -> Bios` gives `Bios(maker:, version:, date:)`: the firmware, on Windows and Linux. It needs `System` ([spec 14.25](../../../../docs/spec/14-standard-library/25-system.md#every-part-of-the-machine)). The spec doesn't say what type `date` is (see the group README), so no case uses it.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-read-the-firmware](basic-read-the-firmware.kav) | basic | positive | returned from a `pub fn` with `uses System` |
| n/a | inputs | | it takes no arguments |
| [nest-passed-to-a-label](nest-passed-to-a-label.kav) | nest | positive | the version passed to a function |
| [chain-maker-in-capitals](chain-maker-in-capitals.kav) | chain | positive | `maker.upper()` |
| n/a | edges | | no argument to push to an edge |
| [misuse-needs-system](misuse-needs-system.kav) | misuse | negative | `uses Console` doesn't allow it |
| [recipes-firmware-line](recipes-firmware-line.kav) | recipes | positive | a support line, "unknown" for what isn't told |
| [stages-test-needs-uses.cases.toml](../stages-test-needs-uses.cases.toml), row `std.system.bios` | stages | negative | `main` has every capability; a `test` block without `uses` is refused at check |
