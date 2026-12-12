# std.system.devices

`system.devices() -> [Device]` lists every device the system knows: `Device(kind:, name:, maker:, driver:, driver_version:, connected:)`, `kind` one of the texts `"bluetooth"`, `"network"`, `"audio"`, `"display"`, `"gpu"`, `"keyboard"`, `"mouse"`, `"storage"`, `"usb"`, `"camera"`, `"printer"`, `"processor"`, `"other"`. Windows and Linux. It needs `System` ([spec 14.25](../../../../docs/spec/14-standard-library/25-system.md#every-part-of-the-machine)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-bluetooth-devices](basic-bluetooth-devices.kav) | basic | positive | filtered by kind, as the spec's example does |
| [conformance: system-device-kinds-are-the-listed-ones](../../../conformance/14-standard-library/system-device-kinds-are-the-listed-ones.kav) | basic | positive | each kind is a listed one |
| n/a | forms | | it takes no arguments: one way to call it |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| n/a | inputs | | it takes no arguments |
| n/a | types | | it takes nothing and gives a value of one fixed type; it has no type parameter |
| [nest-count-in-a-template](nest-count-in-a-template.kav) | nest | positive | inside a text template |
| [chain-kinds-of-connected](chain-kinds-of-connected.kav) | chain | positive | connected devices mapped to their kinds |
| [places-in-a-spawned-task.cases.toml](../places-in-a-spawned-task.cases.toml) | places | positive, 1 row | read in a helper a spawned task runs: row `devices` |
| [mix-in-a-record.cases.toml](../mix-in-a-record.cases.toml) | mix | positive, 1 row | checked into an anonymous record's field: row `devices` |
| n/a | edges | | no argument to push to an edge |
| [misuse-kind-is-text](misuse-kind-is-text.kav) | misuse | negative | no `DeviceKind` type |
| n/a | fails | | nothing here fails: what a system doesn't say comes back as `""`, 0 or an empty list (14.25) |
| [recipes-is-a-camera-plugged-in](recipes-is-a-camera-plugged-in.kav) | recipes | positive | the connected cameras, or none |
| [stages-test-needs-uses.cases.toml](../stages-test-needs-uses.cases.toml), row `std.system.devices` | stages | negative | `main` has every capability; a `test` block without `uses` is refused at check |
