# std.system.running

`system.running() -> [RunningApp]` lists each program running: `RunningApp(pid:, name:, path:, memory:)`, `memory` its resident bytes, `path` `""` where the system doesn't show it. It needs `System.critical.read` ([spec 14.25](../../../../docs/spec/14-standard-library/25-system.md#programs-ports-and-users)). Other people's programs are private, so cases print only a check of the list's shape.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-programs-with-memory](basic-programs-with-memory.kav) | basic | positive | every `memory` is 0 or more |
| n/a | forms | | it takes no arguments: one way to call it |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| n/a | inputs | | it takes no arguments |
| n/a | types | | it takes nothing and gives a value of one fixed type; it has no type parameter |
| n/a | nest | | the list is private: a case may not print or combine it |
| n/a | chain | | the list is private: a case may not print or combine it |
| [places-in-a-spawned-task.cases.toml](../places-in-a-spawned-task.cases.toml) | places | positive, 1 row | read in a helper a spawned task runs: row `running` |
| [mix-in-a-record.cases.toml](../mix-in-a-record.cases.toml) | mix | positive, 1 row | checked into an anonymous record's field: row `running` |
| n/a | edges | | no argument to push to an edge |
| [misuse-no-uses-clause](misuse-no-uses-clause.kav) | misuse | negative | a `pub fn` without `uses` |
| [conformance: system-running-needs-critical-read](../../../conformance/14-standard-library/system-running-needs-critical-read.kav) | misuse | negative | `uses System` doesn't cover it |
| n/a | fails | | nothing here fails: what a system doesn't say comes back as `""`, 0 or an empty list (14.25) |
| [recipes-biggest-program](recipes-biggest-program.kav) | recipes | positive | the program holding the most memory, on programs written in the case |
| [stages-test-needs-uses.cases.toml](../stages-test-needs-uses.cases.toml), row `std.system.running` | stages | negative | `main` has every capability; a `test` block without `uses` is refused at check |
