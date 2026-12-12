# std.system.sensors

`system.sensors() -> [Sensor]` lists each sensor: `Sensor(name:, kind:, value:)`, `kind` a `SensorKind` (`Temperature` in °C, `Fan` in RPM, `Voltage` in volts, `Power` in watts). Linux, and temperatures on Windows. It needs `System` ([spec 14.25](../../../../docs/spec/14-standard-library/25-system.md#every-part-of-the-machine)). Readings change from moment to moment, so no case prints one.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-temperatures](basic-temperatures.kav) | basic | positive | the temperature sensors are a part of the list |
| [conformance: system-part-kinds-are-closed-unions](../../../conformance/14-standard-library/system-part-kinds-are-closed-unions.kav) | basic | positive | every `SensorKind` |
| n/a | forms | | it takes no arguments: one way to call it |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| n/a | inputs | | it takes no arguments |
| n/a | types | | it takes nothing and gives a value of one fixed type; it has no type parameter |
| [nest-passed-to-a-count](nest-passed-to-a-count.kav) | nest | positive | the list passed to a function |
| [chain-fan-names](chain-fan-names.kav) | chain | positive | fans mapped to their names |
| [places-in-a-spawned-task.cases.toml](../places-in-a-spawned-task.cases.toml) | places | positive, 1 row | read in a helper a spawned task runs: row `sensors` |
| [mix-in-a-record.cases.toml](../mix-in-a-record.cases.toml) | mix | positive, 1 row | checked into an anonymous record's field: row `sensors` |
| n/a | edges | | no argument to push to an edge |
| [misuse-needs-system](misuse-needs-system.kav) | misuse | negative | a `pub fn` without `uses` |
| n/a | fails | | nothing here fails: what a system doesn't say comes back as `""`, 0 or an empty list (14.25) |
| n/a | recipes | | a recipe compares readings, and the spec doesn't give the type of `value` (see the group README) |
| [stages-test-needs-uses.cases.toml](../stages-test-needs-uses.cases.toml), row `std.system.sensors` | stages | negative | `main` has every capability; a `test` block without `uses` is refused at check |
