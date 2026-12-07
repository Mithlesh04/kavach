# std.system.model

`system.model() -> MachineModel` gives `MachineModel(maker:, product:, family:)`: the machine itself, a laptop's name or a server's model (on macOS `product` only). It needs `System` ([spec 14.25](../../../../docs/spec/14-standard-library/25-system.md#every-part-of-the-machine)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-read-the-machine-model](basic-read-the-machine-model.kav) | basic | positive | read with its type written out |
| n/a | inputs | | it takes no arguments |
| [nest-product-in-a-template](nest-product-in-a-template.kav) | nest | positive | inside a text template |
| [chain-family-trimmed](chain-family-trimmed.kav) | chain | positive | `family.trim()` |
| n/a | edges | | no argument to push to an edge |
| [misuse-needs-system](misuse-needs-system.kav) | misuse | negative | a `pub fn` without `uses` |
| [recipes-machine-name](recipes-machine-name.kav) | recipes | positive | maker and product, or the product alone |
| [stages-test-needs-uses.cases.toml](../stages-test-needs-uses.cases.toml), row `std.system.model` | stages | negative | `main` has every capability; a `test` block without `uses` is refused at check |
