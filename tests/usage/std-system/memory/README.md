# std.system.memory

`system.memory() -> Memory` gives `Memory(total:, available:)` in bytes: the machine's memory, and how much a program could still take without the system swapping. It needs `System` ([spec 14.25](../../../../docs/spec/14-standard-library/25-system.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-available-fits-in-total](basic-available-fits-in-total.kav) | basic | positive | `available <= total`, in a `pub fn` with `uses System` |
| n/a | forms | | it takes no arguments: one way to call it |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| n/a | inputs | | it takes no arguments |
| n/a | types | | it takes nothing and gives a value of one fixed type; it has no type parameter |
| [nest-total-in-gigabytes](nest-total-in-gigabytes.kav) | nest | positive | a field inside arithmetic |
| [chain-memory-in-use](chain-memory-in-use.kav) | chain | positive | total less available |
| [places-in-a-spawned-task.cases.toml](../places-in-a-spawned-task.cases.toml) | places | positive, 1 row | read in a helper a spawned task runs: row `memory` |
| [mix-in-a-record.cases.toml](../mix-in-a-record.cases.toml) | mix | positive, 1 row | checked into an anonymous record's field: row `memory` |
| n/a | edges | | no argument to push to an edge; the sizes are the machine's |
| [misuse-no-free-field](misuse-no-free-field.kav) | misuse | negative | there is no `free` field |
| [conformance: system-details-need-the-capability](../../../conformance/14-standard-library/system-details-need-the-capability.kav) | misuse | negative | it needs `uses System` |
| n/a | fails | | nothing here fails: what a system doesn't say comes back as `""`, 0 or an empty list (14.25) |
| [recipes-batch-fits-in-memory](recipes-batch-fits-in-memory.kav) | recipes | positive | batches sized to a quarter of the memory available |
| [stages-test-needs-uses.cases.toml](../stages-test-needs-uses.cases.toml), row `std.system.memory` | stages | negative | `main` has every capability; a `test` block without `uses` is refused at check |
