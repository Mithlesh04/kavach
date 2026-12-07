# std.system.memory_modules

`system.memory_modules() -> [MemoryModule]` lists each memory slot: `MemoryModule(slot:, size:, kind:, mhz:, maker:, part:)`; an empty slot has `size` 0. Windows, and Linux for root; elsewhere the list is empty. It needs `System` ([spec 14.25](../../../../docs/spec/14-standard-library/25-system.md#every-part-of-the-machine)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-filled-slots](basic-filled-slots.kav) | basic | positive | the filled slots are a part of the list |
| n/a | inputs | | it takes no arguments |
| [nest-count-in-a-template](nest-count-in-a-template.kav) | nest | positive | inside a text template |
| [chain-sizes](chain-sizes.kav) | chain | positive | sizes mapped and checked |
| n/a | edges | | no argument to push to an edge; an empty list is the machine's choice |
| [misuse-needs-system](misuse-needs-system.kav) | misuse | negative | a `pub fn` without `uses` |
| [recipes-free-slots-for-an-upgrade](recipes-free-slots-for-an-upgrade.kav) | recipes | positive | empty slots and the memory fitted |
| [stages-test-needs-uses.cases.toml](../stages-test-needs-uses.cases.toml), row `std.system.memory_modules` | stages | negative | `main` has every capability; a `test` block without `uses` is refused at check |
