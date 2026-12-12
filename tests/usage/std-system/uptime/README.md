# std.system.uptime

`system.uptime() -> Duration` gives how long since the machine started (14.4). It needs `System` ([spec 14.25](../../../../docs/spec/14-standard-library/25-system.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-since-the-machine-started](basic-since-the-machine-started.kav) | basic | positive | longer than `0.ms` |
| n/a | forms | | it takes no arguments: one way to call it |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| n/a | inputs | | it takes no arguments |
| n/a | types | | it takes nothing and gives a value of one fixed type; it has no type parameter |
| [nest-added-to-a-duration](nest-added-to-a-duration.kav) | nest | positive | inside `Duration` arithmetic |
| [chain-in-seconds](chain-in-seconds.kav) | chain | positive | `.ms / 1000` |
| [places-in-a-spawned-task.cases.toml](../places-in-a-spawned-task.cases.toml) | places | positive, 1 row | read in a helper a spawned task runs: row `uptime` |
| [mix-in-a-record.cases.toml](../mix-in-a-record.cases.toml) | mix | positive, 1 row | checked into an anonymous record's field: row `uptime` |
| n/a | edges | | no argument to push to an edge; the time is the machine's |
| [misuse-a-duration-is-not-an-int](misuse-a-duration-is-not-an-int.kav) | misuse | negative | a `Duration` is not an `Int` |
| n/a | fails | | nothing here fails: what a system doesn't say comes back as `""`, 0 or an empty list (14.25) |
| [recipes-uptime-in-hours](recipes-uptime-in-hours.kav) | recipes | positive | whole hours up, for a status page |
| [stages-test-needs-uses.cases.toml](../stages-test-needs-uses.cases.toml), row `std.system.uptime` | stages | negative | `main` has every capability; a `test` block without `uses` is refused at check |
