# std.system.memory

`system.memory() -> Memory` gives `Memory(total:, available:)` in bytes: the machine's memory, and how much a program could still take without the system swapping. It needs `System` ([spec 14.25](../../../../docs/spec/14-standard-library/25-system.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-available-fits-in-total](basic-available-fits-in-total.kav) | basic | positive | `available <= total`, in a `pub fn` with `uses System` |
| n/a | inputs | | it takes no arguments |
| [nest-total-in-gigabytes](nest-total-in-gigabytes.kav) | nest | positive | a field inside arithmetic |
| [chain-memory-in-use](chain-memory-in-use.kav) | chain | positive | total less available |
| n/a | edges | | no argument to push to an edge; the sizes are the machine's |
| [misuse-no-free-field](misuse-no-free-field.kav) | misuse | negative | there is no `free` field |
| [recipes-batch-fits-in-memory](recipes-batch-fits-in-memory.kav) | recipes | positive | batches sized to a quarter of the memory available |
| [conformance: system-details-need-the-capability](../../../conformance/14-standard-library/system-details-need-the-capability.kav) | misuse | negative | it needs `uses System` |
| [stages-test-needs-uses.cases.toml](../stages-test-needs-uses.cases.toml), row `std.system.memory` | stages | negative | `main` has every capability; a `test` block without `uses` is refused at check |
