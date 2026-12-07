# std.process.cpu_ms

`process.cpu_ms() -> Int` gives the processor time this program has spent so far, on all its threads, in milliseconds. It needs no capability ([spec 14.23](../../../../docs/spec/14-standard-library/23-process.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-time-budget](basic-time-budget.kav) | basic | positive | never below 0, in a `pub fn` with no `uses` |
| n/a | inputs | | it takes no arguments |
| [nest-in-seconds](nest-in-seconds.kav) | nest | positive | inside arithmetic |
| n/a | chain | | it gives an `Int`; a second call may give more, so a chain shows nothing `nest` doesn't |
| [edges-never-goes-back](edges-never-goes-back.kav) | edges | positive | never goes down |
| [misuse-milliseconds-are-an-int](misuse-milliseconds-are-an-int.kav) | misuse | negative | an `Int`, not a `Duration` |
| [conformance: process-peak-bytes-needs-no-capability](../../../conformance/14-standard-library/process-peak-bytes-needs-no-capability.kav) | basic | positive | 0 or more, with no capability |
| [recipes-check-a-time-budget](recipes-check-a-time-budget.kav) | recipes | positive | work checked against a time budget |
| [stages-no-capability-in-a-test.cases.toml](../stages-no-capability-in-a-test.cases.toml), row `std.process.cpu_ms` | stages | positive | needs no capability, so a `test` block given none may call it |
