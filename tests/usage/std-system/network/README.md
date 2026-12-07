# std.system.network

`system.network() -> [Adapter]` lists each network adapter: `Adapter(name:, description:, kind:, connected:, mbps:, addresses:)`, `kind` an `AdapterKind` (`Ethernet`, `WiFi`, `Bluetooth`, `Loopback`, `Other`). Windows and Linux. It needs `System` ([spec 14.25](../../../../docs/spec/14-standard-library/25-system.md#every-part-of-the-machine)). Names and addresses are the machine's, so no case prints them.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-connected-adapters](basic-connected-adapters.kav) | basic | positive | the connected ones are a part of the list |
| n/a | inputs | | it takes no arguments |
| [nest-loopback-in-a-lambda](nest-loopback-in-a-lambda.kav) | nest | positive | the kind compared inside a lambda |
| [chain-addresses-of-connected](chain-addresses-of-connected.kav) | chain | positive | connected adapters' addresses counted |
| n/a | edges | | no argument to push to an edge |
| [misuse-needs-system](misuse-needs-system.kav) | misuse | negative | `uses Console` doesn't allow it |
| [recipes-is-the-machine-online](recipes-is-the-machine-online.kav) | recipes | positive | connected through an adapter other than loopback |
| [conformance: system-part-kinds-are-closed-unions](../../../conformance/14-standard-library/system-part-kinds-are-closed-unions.kav) | basic | positive | every `AdapterKind` |
| [stages-test-needs-uses.cases.toml](../stages-test-needs-uses.cases.toml), row `std.system.network` | stages | negative | `main` has every capability; a `test` block without `uses` is refused at check |
