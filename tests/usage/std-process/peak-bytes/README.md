# std.process.peak_bytes

`process.peak_bytes() -> Int` gives the most memory this program has held so far, in bytes. It needs no capability ([spec 14.23](../../../../docs/spec/14-standard-library/23-process.md)). The amount is the machine's, so cases print only what holds everywhere.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-memory-budget](basic-memory-budget.kav) | basic | positive | read in a `pub fn` with no `uses` |
| [conformance: process-peak-bytes-needs-no-capability](../../../conformance/14-standard-library/process-peak-bytes-needs-no-capability.kav) | basic | positive | above 0, with `cpu_ms` |
| n/a | forms | | it takes no arguments: one way to call it |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| n/a | inputs | | it takes no arguments |
| n/a | types | | it takes nothing and gives an `Int`; it has no type parameter |
| [nest-in-megabytes](nest-in-megabytes.kav) | nest | positive | inside arithmetic |
| n/a | chain | | it gives an `Int`; a second call may give more, so a chain shows nothing `nest` doesn't |
| [places-costs-in-a-spawned-task.cases.toml](../places-costs-in-a-spawned-task.cases.toml) | places | positive, 1 row | the call a spawned task makes: row `peak_bytes` |
| [mix-costs-in-a-for-loop.cases.toml](../mix-costs-in-a-for-loop.cases.toml) | mix | positive, 1 row | read in a `for` loop, kept in a list: row `peak_bytes` |
| [edges-never-shrinks](edges-never-shrinks.kav) | edges | positive | never goes down |
| [misuse-takes-no-arguments](misuse-takes-no-arguments.kav) | misuse | negative | a program name given |
| n/a | fails | | it never fails and needs no capability (14.23) |
| [recipes-check-a-memory-limit](recipes-check-a-memory-limit.kav) | recipes | positive | the peak checked against a limit |
| [recipes-rows-then-the-peak](recipes-rows-then-the-peak.kav) | recipes | positive | the peak after building rows, in mebibytes |
| [recipes-after-tasks-end](recipes-after-tasks-end.kav) | recipes | positive | the peak after three tasks end |
| [stages-no-capability-in-a-test.cases.toml](../stages-no-capability-in-a-test.cases.toml), row `std.process.peak_bytes` | stages | positive | needs no capability, so a `test` block given none may call it |
