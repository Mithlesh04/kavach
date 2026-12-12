# std.system.battery

`system.battery() -> Battery?` gives `Battery(percent:, charging:, on_power:, minutes_left:)`, or `none` with no battery; `minutes_left` is -1 while charging or not known. It needs `System` ([spec 14.25](../../../../docs/spec/14-standard-library/25-system.md#every-part-of-the-machine)). A container has no battery, but the cases hold either way.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-on-mains-or-battery](basic-on-mains-or-battery.kav) | basic | positive | read with `if let` |
| [conformance: system-battery-stays-in-range](../../../conformance/14-standard-library/system-battery-stays-in-range.kav) | basic | positive | `percent` and `minutes_left` stay in range |
| n/a | forms | | it takes no arguments: one way to call it |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| n/a | inputs | | it takes no arguments |
| n/a | types | | it takes nothing and gives a value of one fixed type; it has no type parameter |
| [nest-percent-passed-on](nest-percent-passed-on.kav) | nest | positive | the charge, or 100, passed to a function |
| [chain-percent-or-full](chain-percent-or-full.kav) | chain | positive | `minutes_left` through `?.` and `??` |
| [places-in-a-spawned-task.cases.toml](../places-in-a-spawned-task.cases.toml) | places | positive, 1 row | read in a helper a spawned task runs: row `battery` |
| [mix-in-a-record.cases.toml](../mix-in-a-record.cases.toml) | mix | positive, 1 row | checked into an anonymous record's field: row `battery` |
| n/a | edges | | no argument to push to an edge; `none` is the machine's choice |
| [misuse-battery-may-be-none](misuse-battery-may-be-none.kav) | misuse | negative | `Battery?` kept as `Battery` |
| n/a | fails | | nothing here fails: what a system doesn't say comes back as `""`, 0 or an empty list (14.25) |
| [recipes-pause-on-low-battery](recipes-pause-on-low-battery.kav) | recipes | positive | a long job pauses below 20% on battery |
| [stages-test-needs-uses.cases.toml](../stages-test-needs-uses.cases.toml), row `std.system.battery` | stages | negative | `main` has every capability; a `test` block without `uses` is refused at check |
