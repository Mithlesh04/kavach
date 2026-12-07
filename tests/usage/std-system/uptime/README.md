# std.system.uptime

`system.uptime() -> Duration` gives how long since the machine started (14.4). It needs `System` ([spec 14.25](../../../../docs/spec/14-standard-library/25-system.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-since-the-machine-started](basic-since-the-machine-started.kav) | basic | positive | longer than `0.ms` |
| n/a | inputs | | it takes no arguments |
| [nest-added-to-a-duration](nest-added-to-a-duration.kav) | nest | positive | inside `Duration` arithmetic |
| [chain-in-seconds](chain-in-seconds.kav) | chain | positive | `.ms / 1000` |
| n/a | edges | | no argument to push to an edge; the time is the machine's |
| [misuse-a-duration-is-not-an-int](misuse-a-duration-is-not-an-int.kav) | misuse | negative | a `Duration` is not an `Int` |
| [recipes-uptime-in-hours](recipes-uptime-in-hours.kav) | recipes | positive | whole hours up, for a status page |
| [stages-test-needs-uses.cases.toml](../stages-test-needs-uses.cases.toml), row `std.system.uptime` | stages | negative | `main` has every capability; a `test` block without `uses` is refused at check |
