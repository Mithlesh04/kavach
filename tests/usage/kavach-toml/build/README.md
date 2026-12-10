# kavach-toml/build

`[build]`: how `kavach build` writes the executable ([10.5](../../../../docs/spec/10-modules-and-packages/05-command-line.md)) and ships it as an app ([10.17](../../../../docs/spec/10-modules-and-packages/17-shipping-an-app.md)), and `[build.release]`, which only `kavach build --release` reads ([7.4](../../../../docs/spec/07-contracts.md#74-how-contracts-are-checked), [12.7](../../../../docs/spec/12-maintainability.md#127-one-way-to-write-it)). The app settings and `icon` are checked by every command that reads the project (10.17), so their errors hold at every stage. All the app settings together are the conformance test [app-settings-are-kavach-toml-keys](../../../conformance/10-modules/app-settings-are-kavach-toml-keys/src/main.kav).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-keys.cases.toml](basic-keys.cases.toml) | basic | positive, 7 rows | each key alone is valid |
| [basic-version-flag-off](basic-version-flag-off.kav) | basic | positive | `version_flag = false` written out |
| [basic-console-false](basic-console-false.kav) | basic | positive | `console = false` on Linux and macOS |
| [basic-release-section](basic-release-section.kav) | basic | positive | `[build.release]` is accepted |
| [misuse-app-settings.cases.toml](misuse-app-settings.cases.toml) | misuse | negative, 10 rows | display name, categories, identifier and version that break the rules |
| [misuse-icon-not-png](misuse-icon-not-png.kav) | misuse | negative | an icon that isn't a PNG |
| [misuse-unknown-key.cases.toml](misuse-unknown-key.cases.toml) | misuse | negative, 5 rows | keys `[build]` doesn't have |
| [mix.matrix.toml](mix.matrix.toml) | mix | positive | version_flag and the app settings together |
| n/a | basic | | `version_flag = true` answering `--version`: its second line names the compiler's version |
| n/a | basic | | `icon` with a real PNG: a `File:` holds text, not a picture |
| [stages-console-false-under-run](stages-console-false-under-run.kav) | stages | positive | `kavach run` makes no executable, so it prints as usual |
| [stages-console-false-built](stages-console-false-built.kav) | stages | positive | the built Windows window program prints nowhere, exit code 0 |
