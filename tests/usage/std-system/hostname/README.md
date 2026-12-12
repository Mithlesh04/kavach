# std.system.hostname

`system.hostname() -> String` gives the machine's name on its network. It needs `System` ([spec 14.25](../../../../docs/spec/14-standard-library/25-system.md)). The name is private to the machine, so cases never print or compare it.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-read-the-name](basic-read-the-name.kav) | basic | positive | read as text; only whether it is empty is printed |
| n/a | forms | | it takes no arguments: one way to call it |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| n/a | inputs | | it takes no arguments |
| n/a | types | | it takes nothing and gives a value of one fixed type; it has no type parameter |
| n/a | nest | | the value is private: a case may not print or combine it |
| n/a | chain | | the value is private: a case may not print or combine it |
| [places-in-a-spawned-task.cases.toml](../places-in-a-spawned-task.cases.toml) | places | positive, 1 row | read in a helper a spawned task runs: row `hostname` |
| [mix-in-a-record.cases.toml](../mix-in-a-record.cases.toml) | mix | positive, 1 row | checked into an anonymous record's field: row `hostname` |
| n/a | edges | | no argument to push to an edge |
| [misuse-needs-system](misuse-needs-system.kav) | misuse | negative | `uses Console` doesn't allow it |
| n/a | fails | | nothing here fails: what a system doesn't say comes back as `""`, 0 or an empty list (14.25) |
| [recipes-name-for-a-log](recipes-name-for-a-log.kav) | recipes | positive | a log tag, "unknown" for an empty name; the real name is never printed |
| [stages-test-needs-uses.cases.toml](../stages-test-needs-uses.cases.toml), row `std.system.hostname` | stages | negative | `main` has every capability; a `test` block without `uses` is refused at check |
