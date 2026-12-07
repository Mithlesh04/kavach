# kavach-toml/package

`[package]`: the package's `name`, `version`, `edition`, `description` and `unsafe` ([10.4](../../../../docs/spec/10-modules-and-packages/04-kavach-toml.md), [10.11](../../../../docs/spec/10-modules-and-packages/11-settings-reference.md)). An edition Kavach doesn't have is an error ([10.8](../../../../docs/spec/10-modules-and-packages/08-editions.md)); `unsafe = true` lets the package use `unsafe` ([6.4](../../../../docs/spec/06-memory.md#64-level-4-unsafe)). Leaving `unsafe` out refuses an `unsafe` block: that case is the conformance test [unsafe-needs-opt-in](../../../conformance/06-memory/unsafe-needs-opt-in.kav).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-keys.cases.toml](basic-keys.cases.toml) | basic | positive, 5 rows | each key alone is valid |
| [basic-unsafe](basic-unsafe.kav) | basic | positive | `unsafe = true` allows an unsafe block |
| [misuse-unsafe-false](misuse-unsafe-false.kav) | misuse | negative | `unsafe = false` written out refuses an unsafe block |
| [misuse-edition.cases.toml](misuse-edition.cases.toml) | misuse | negative, 4 rows | an edition Kavach doesn't have |
| [misuse-unknown-key.cases.toml](misuse-unknown-key.cases.toml) | misuse | negative, 5 rows | keys `[package]` doesn't have |
| [mix.matrix.toml](mix.matrix.toml) | mix | positive, negative | edition, version, description and unsafe together |
| n/a | stages | | `name` and `version` show only in `kavach version`; `unsafe` is checked when compiling |
