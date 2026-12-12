# std.system.model

`system.model() -> MachineModel` gives `MachineModel(maker:, product:, family:)`: the machine itself, a laptop's name or a server's model (on macOS `product` only). It needs `System` ([spec 14.25](../../../../docs/spec/14-standard-library/25-system.md#every-part-of-the-machine)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-read-the-machine-model](basic-read-the-machine-model.kav) | basic | positive | read with its type written out |
| n/a | forms | | it takes no arguments: one way to call it |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| n/a | inputs | | it takes no arguments |
| n/a | types | | it takes nothing and gives a value of one fixed type; it has no type parameter |
| [nest-product-in-a-template](nest-product-in-a-template.kav) | nest | positive | inside a text template |
| [chain-family-trimmed](chain-family-trimmed.kav) | chain | positive | `family.trim()` |
| [places-in-a-spawned-task.cases.toml](../places-in-a-spawned-task.cases.toml) | places | positive, 1 row | read in a helper a spawned task runs: row `model` |
| [mix-in-a-record.cases.toml](../mix-in-a-record.cases.toml) | mix | positive, 1 row | checked into an anonymous record's field: row `model` |
| n/a | edges | | no argument to push to an edge |
| [misuse-needs-system](misuse-needs-system.kav) | misuse | negative | a `pub fn` without `uses` |
| n/a | fails | | nothing here fails: what a system doesn't say comes back as `""`, 0 or an empty list (14.25) |
| [recipes-machine-name](recipes-machine-name.kav) | recipes | positive | maker and product, or the product alone |
| [stages-test-needs-uses.cases.toml](../stages-test-needs-uses.cases.toml), row `std.system.model` | stages | negative | `main` has every capability; a `test` block without `uses` is refused at check |
