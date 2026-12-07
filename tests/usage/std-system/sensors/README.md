# std.system.sensors

`system.sensors() -> [Sensor]` lists each sensor: `Sensor(name:, kind:, value:)`, `kind` a `SensorKind` (`Temperature` in °C, `Fan` in RPM, `Voltage` in volts, `Power` in watts). Linux, and temperatures on Windows. It needs `System` ([spec 14.25](../../../../docs/spec/14-standard-library/25-system.md#every-part-of-the-machine)). Readings change from moment to moment, so no case prints one.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-temperatures](basic-temperatures.kav) | basic | positive | the temperature sensors are a part of the list |
| n/a | inputs | | it takes no arguments |
| [nest-passed-to-a-count](nest-passed-to-a-count.kav) | nest | positive | the list passed to a function |
| [chain-fan-names](chain-fan-names.kav) | chain | positive | fans mapped to their names |
| n/a | edges | | no argument to push to an edge |
| [misuse-needs-system](misuse-needs-system.kav) | misuse | negative | a `pub fn` without `uses` |
| n/a | recipes | | a recipe compares readings, and the spec doesn't give the type of `value` (see the group README) |
| [conformance: system-part-kinds-are-closed-unions](../../../conformance/14-standard-library/system-part-kinds-are-closed-unions.kav) | basic | positive | every `SensorKind` |
| [stages-test-needs-uses.cases.toml](../stages-test-needs-uses.cases.toml), row `std.system.sensors` | stages | negative | `main` has every capability; a `test` block without `uses` is refused at check |
