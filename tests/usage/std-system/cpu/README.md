# std.system.cpu

`system.cpu() -> Cpu` gives `Cpu(model:, vendor:, mhz:)`: the processor's name, its maker and its rated speed; `""` and 0 where the system doesn't say. It needs `System` ([spec 14.25](../../../../docs/spec/14-standard-library/25-system.md)). The model and maker are the machine's, so no case prints them.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-speed-or-zero](basic-speed-or-zero.kav) | basic | positive | `mhz` is 0 or more |
| n/a | forms | | it takes no arguments: one way to call it |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| n/a | inputs | | it takes no arguments |
| n/a | types | | it takes nothing and gives a value of one fixed type; it has no type parameter |
| [nest-maker-in-a-list](nest-maker-in-a-list.kav) | nest | positive | inside a list literal |
| [chain-speed-in-gigahertz](chain-speed-in-gigahertz.kav) | chain | positive | a field fed to arithmetic |
| [places-in-a-spawned-task.cases.toml](../places-in-a-spawned-task.cases.toml) | places | positive, 1 row | read in a helper a spawned task runs: row `cpu` |
| [mix-in-a-record.cases.toml](../mix-in-a-record.cases.toml) | mix | positive, 1 row | checked into an anonymous record's field: row `cpu` |
| n/a | edges | | no argument to push to an edge; the values are the machine's |
| [misuse-cores-are-elsewhere](misuse-cores-are-elsewhere.kav) | misuse | negative | a `Cpu` has no `cores` field |
| [conformance: system-cpu-needs-system](../../../conformance/14-standard-library/system-cpu-needs-system.kav) | misuse | negative | it needs `uses System` |
| n/a | fails | | nothing here fails: what a system doesn't say comes back as `""`, 0 or an empty list (14.25) |
| [recipes-benchmark-header](recipes-benchmark-header.kav) | recipes | positive | a benchmark header, "unknown" for what isn't told |
| [stages-test-needs-uses.cases.toml](../stages-test-needs-uses.cases.toml), row `std.system.cpu` | stages | negative | `main` has every capability; a `test` block without `uses` is refused at check |
