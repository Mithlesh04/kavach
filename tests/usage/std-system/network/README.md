# std.system.network

`system.network() -> [Adapter]` lists each network adapter: `Adapter(name:, description:, kind:, connected:, mbps:, addresses:)`, `kind` an `AdapterKind` (`Ethernet`, `WiFi`, `Bluetooth`, `Loopback`, `Other`). Windows and Linux. It needs `System` ([spec 14.25](../../../../docs/spec/14-standard-library/25-system.md#every-part-of-the-machine)). Names and addresses are the machine's, so no case prints them.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-connected-adapters](basic-connected-adapters.kav) | basic | positive | the connected ones are a part of the list |
| [conformance: system-part-kinds-are-closed-unions](../../../conformance/14-standard-library/system-part-kinds-are-closed-unions.kav) | basic | positive | every `AdapterKind` |
| n/a | forms | | it takes no arguments: one way to call it |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| n/a | inputs | | it takes no arguments |
| n/a | types | | it takes nothing and gives a value of one fixed type; it has no type parameter |
| [nest-loopback-in-a-lambda](nest-loopback-in-a-lambda.kav) | nest | positive | the kind compared inside a lambda |
| [chain-addresses-of-connected](chain-addresses-of-connected.kav) | chain | positive | connected adapters' addresses counted |
| [places-in-a-spawned-task.cases.toml](../places-in-a-spawned-task.cases.toml) | places | positive, 1 row | read in a helper a spawned task runs: row `network` |
| [mix-in-a-record.cases.toml](../mix-in-a-record.cases.toml) | mix | positive, 1 row | checked into an anonymous record's field: row `network` |
| n/a | edges | | no argument to push to an edge |
| [misuse-needs-system](misuse-needs-system.kav) | misuse | negative | `uses Console` doesn't allow it |
| n/a | fails | | nothing here fails: what a system doesn't say comes back as `""`, 0 or an empty list (14.25) |
| [recipes-is-the-machine-online](recipes-is-the-machine-online.kav) | recipes | positive | connected through an adapter other than loopback |
| [stages-test-needs-uses.cases.toml](../stages-test-needs-uses.cases.toml), row `std.system.network` | stages | negative | `main` has every capability; a `test` block without `uses` is refused at check |
