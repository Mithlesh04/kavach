# std.process.peak_bytes

`process.peak_bytes() -> Int` gives the most memory this program has held so far, in bytes. It needs no capability ([spec 14.23](../../../../docs/spec/14-standard-library/23-process.md)). The amount is the machine's, so cases print only what holds everywhere.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-memory-budget](basic-memory-budget.kav) | basic | positive | read in a `pub fn` with no `uses` |
| n/a | inputs | | it takes no arguments |
| [nest-in-megabytes](nest-in-megabytes.kav) | nest | positive | inside arithmetic |
| n/a | chain | | it gives an `Int`; a second call may give more, so a chain shows nothing `nest` doesn't |
| [edges-never-shrinks](edges-never-shrinks.kav) | edges | positive | never goes down |
| [misuse-takes-no-arguments](misuse-takes-no-arguments.kav) | misuse | negative | a program name given |
| [conformance: process-peak-bytes-needs-no-capability](../../../conformance/14-standard-library/process-peak-bytes-needs-no-capability.kav) | basic | positive | above 0, with `cpu_ms` |
| [recipes-check-a-memory-limit](recipes-check-a-memory-limit.kav) | recipes | positive | the peak checked against a limit |
| [stages-no-capability-in-a-test.cases.toml](../stages-no-capability-in-a-test.cases.toml), row `std.process.peak_bytes` | stages | positive | needs no capability, so a `test` block given none may call it |
