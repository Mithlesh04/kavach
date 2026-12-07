# std.system.drivers

`system.drivers() -> [Driver]` lists the drivers loaded: `Driver(name:, version:)`. Windows and Linux. It needs `System` ([spec 14.25](../../../../docs/spec/14-standard-library/25-system.md#every-part-of-the-machine)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-drivers-loaded](basic-drivers-loaded.kav) | basic | positive | one name per driver |
| n/a | inputs | | it takes no arguments |
| [nest-count-in-a-template](nest-count-in-a-template.kav) | nest | positive | inside a text template |
| [chain-sorted-names](chain-sorted-names.kav) | chain | positive | mapped to names and sorted |
| n/a | edges | | no argument to push to an edge |
| [misuse-needs-system](misuse-needs-system.kav) | misuse | negative | `uses Console` doesn't allow it |
| [recipes-is-a-driver-loaded](recipes-is-a-driver-loaded.kav) | recipes | positive | whether a driver is loaded, and its version |
| [stages-test-needs-uses.cases.toml](../stages-test-needs-uses.cases.toml), row `std.system.drivers` | stages | negative | `main` has every capability; a `test` block without `uses` is refused at check |
