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
| [forms.cases.toml](forms.cases.toml) | forms | positive, 6 rows | `unsafe = true` under a header, as dotted keys, an inline table, with literal, quoted and triple-quoted text |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 10 rows | names, versions, a description, the edition and `unsafe` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 9 rows | empty text, the smallest and largest version, Unicode and quotes in a description |
| [places-workspace-root](places-workspace-root.kav) | places | positive | a workspace root's own `[package]` lets its program use `unsafe` |
| [places-dependency-package](places-dependency-package.kav) | places | positive | a path dependency's own `[package]` |
| [recipes-notes-app-package](recipes-notes-app-package.kav) | recipes | positive | a notes app's `[package]` |
| [recipes-a-todo-tool-with-its-version](recipes-a-todo-tool-with-its-version.kav) | recipes | positive | a to-do tool that answers `--version` |
| [recipes-a-package-with-two-modules](recipes-a-package-with-two-modules.kav) | recipes | positive | an edition and two modules under `src/` |
| n/a | types | | the text keys take TOML strings and `unsafe` a boolean (10.11), in [inputs](inputs.cases.toml); another type isn't covered (group README), except an edition Kavach doesn't have ([misuse-edition](misuse-edition.cases.toml)) |
| n/a | nest | | `[package]` has no sub-section (10.11) |
| n/a | chain | | a setting gives no value that feeds a next call |
| n/a | fails | | `[package]` is read when compiling (10.4): nothing about it fails while running |
| n/a | layout | | TOML's own layout (spaces, comments, blank lines) is read by the TOML reader; the tool's layout variants rewrite Kavach code only |
| n/a | stages | | `name` and `version` show only in `kavach version`; `unsafe` is checked when compiling |
