# std.process.cpu_ms

`process.cpu_ms() -> Int` gives the processor time this program has spent so far, on all its threads, in milliseconds. It needs no capability ([spec 14.23](../../../../docs/spec/14-standard-library/23-process.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-time-budget](basic-time-budget.kav) | basic | positive | never below 0, in a `pub fn` with no `uses` |
| [conformance: process-peak-bytes-needs-no-capability](../../../conformance/14-standard-library/process-peak-bytes-needs-no-capability.kav) | basic | positive | 0 or more, with no capability |
| n/a | forms | | it takes no arguments: one way to call it |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| n/a | inputs | | it takes no arguments |
| n/a | types | | it takes nothing and gives an `Int`; it has no type parameter |
| [nest-in-seconds](nest-in-seconds.kav) | nest | positive | inside arithmetic |
| n/a | chain | | it gives an `Int`; a second call may give more, so a chain shows nothing `nest` doesn't |
| [places-costs-in-a-spawned-task.cases.toml](../places-costs-in-a-spawned-task.cases.toml) | places | positive, 1 row | the call a spawned task makes: row `cpu_ms` |
| [mix-costs-in-a-for-loop.cases.toml](../mix-costs-in-a-for-loop.cases.toml) | mix | positive, 1 row | read in a `for` loop, kept in a list: row `cpu_ms` |
| [edges-never-goes-back](edges-never-goes-back.kav) | edges | positive | never goes down |
| [misuse-milliseconds-are-an-int](misuse-milliseconds-are-an-int.kav) | misuse | negative | an `Int`, not a `Duration` |
| n/a | fails | | it never fails and needs no capability (14.23) |
| [recipes-check-a-time-budget](recipes-check-a-time-budget.kav) | recipes | positive | work checked against a time budget |
| [recipes-cost-of-each-step](recipes-cost-of-each-step.kav) | recipes | positive | each step's processor time kept in a list |
| [recipes-a-batch-event-with-its-budget](recipes-a-batch-event-with-its-budget.kav) | recipes | positive | a log event saying whether the batch kept within budget |
| [stages-no-capability-in-a-test.cases.toml](../stages-no-capability-in-a-test.cases.toml), row `std.process.cpu_ms` | stages | positive | needs no capability, so a `test` block given none may call it |
