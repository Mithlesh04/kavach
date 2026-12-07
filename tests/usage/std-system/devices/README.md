# std.system.devices

`system.devices() -> [Device]` lists every device the system knows: `Device(kind:, name:, maker:, driver:, driver_version:, connected:)`, `kind` one of the texts `"bluetooth"`, `"network"`, `"audio"`, `"display"`, `"gpu"`, `"keyboard"`, `"mouse"`, `"storage"`, `"usb"`, `"camera"`, `"printer"`, `"processor"`, `"other"`. Windows and Linux. It needs `System` ([spec 14.25](../../../../docs/spec/14-standard-library/25-system.md#every-part-of-the-machine)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-bluetooth-devices](basic-bluetooth-devices.kav) | basic | positive | filtered by kind, as the spec's example does |
| n/a | inputs | | it takes no arguments |
| [nest-count-in-a-template](nest-count-in-a-template.kav) | nest | positive | inside a text template |
| [chain-kinds-of-connected](chain-kinds-of-connected.kav) | chain | positive | connected devices mapped to their kinds |
| n/a | edges | | no argument to push to an edge |
| [misuse-kind-is-text](misuse-kind-is-text.kav) | misuse | negative | no `DeviceKind` type |
| [recipes-is-a-camera-plugged-in](recipes-is-a-camera-plugged-in.kav) | recipes | positive | the connected cameras, or none |
| [conformance: system-device-kinds-are-the-listed-ones](../../../conformance/14-standard-library/system-device-kinds-are-the-listed-ones.kav) | basic | positive | each kind is a listed one |
| [stages-test-needs-uses.cases.toml](../stages-test-needs-uses.cases.toml), row `std.system.devices` | stages | negative | `main` has every capability; a `test` block without `uses` is refused at check |
