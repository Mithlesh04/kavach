# std.system.memory_modules

`system.memory_modules() -> [MemoryModule]` lists each memory slot: `MemoryModule(slot:, size:, kind:, mhz:, maker:, part:)`; an empty slot has `size` 0. Windows, and Linux for root; elsewhere the list is empty. It needs `System` ([spec 14.25](../../../../docs/spec/14-standard-library/25-system.md#every-part-of-the-machine)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-filled-slots](basic-filled-slots.kav) | basic | positive | the filled slots are a part of the list |
| n/a | forms | | it takes no arguments: one way to call it |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| n/a | inputs | | it takes no arguments |
| n/a | types | | it takes nothing and gives a value of one fixed type; it has no type parameter |
| [nest-count-in-a-template](nest-count-in-a-template.kav) | nest | positive | inside a text template |
| [chain-sizes](chain-sizes.kav) | chain | positive | sizes mapped and checked |
| [places-in-a-spawned-task.cases.toml](../places-in-a-spawned-task.cases.toml) | places | positive, 1 row | read in a helper a spawned task runs: row `memory_modules` |
| [mix-in-a-record.cases.toml](../mix-in-a-record.cases.toml) | mix | positive, 1 row | checked into an anonymous record's field: row `memory_modules` |
| n/a | edges | | no argument to push to an edge; an empty list is the machine's choice |
| [misuse-needs-system](misuse-needs-system.kav) | misuse | negative | a `pub fn` without `uses` |
| n/a | fails | | nothing here fails: what a system doesn't say comes back as `""`, 0 or an empty list (14.25) |
| [recipes-free-slots-for-an-upgrade](recipes-free-slots-for-an-upgrade.kav) | recipes | positive | empty slots and the memory fitted |
| [stages-test-needs-uses.cases.toml](../stages-test-needs-uses.cases.toml), row `std.system.memory_modules` | stages | negative | `main` has every capability; a `test` block without `uses` is refused at check |
