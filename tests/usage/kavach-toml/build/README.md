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
| [forms.cases.toml](forms.cases.toml) | forms | positive, 6 rows | under a header, as dotted keys, an inline table, literal strings, a list over lines, with comments |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 11 rows | each kind of value of the app settings, `console` and `version_flag` |
| [inputs-version-flag-answers](inputs-version-flag-answers.kav) | inputs | positive | `version_flag = true`: `--version` is answered with exit code 0, before `main` |
| [nest.cases.toml](nest.cases.toml) | nest | positive, 6 rows | `[build.release]` with each value, as a header, an inline table and a dotted key |
| [places.cases.toml](places.cases.toml) | places | positive, 3 rows | `[build]` in a workspace root, a member, or both |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 10 rows | empty, one-letter, Unicode and long values that keep to the rules |
| [fails-panic-with-console-false](fails-panic-with-console-false.kav) | fails | failure | a panic still ends a `console = false` program, exit code 101 |
| [recipes-notes-app](recipes-notes-app.kav) | recipes | positive | a notes app's settings for shipping it |
| [recipes-a-chess-app](recipes-a-chess-app.kav) | recipes | positive | a chess app's name, menu place, links and file types |
| [recipes-a-bank-tool-for-release](recipes-a-bank-tool-for-release.kav) | recipes | positive | maker, copyright, `--version` and `[build.release]` |
| n/a | types | | each key takes one TOML type (10.11), in [inputs](inputs.cases.toml); a value of another type isn't covered (group README) |
| n/a | chain | | a setting gives no value that feeds a next call |
| n/a | layout | | TOML's own layout (spaces, comments, blank lines) is read by the TOML reader; the tool's layout variants rewrite Kavach code only |
| n/a | basic | | the lines `version_flag = true` prints for `--version`: its second line names the compiler's version, so [inputs-version-flag-answers](inputs-version-flag-answers.kav) checks the exit code only |
| n/a | basic | | `icon` with a real PNG: a `File:` holds text, not a picture |
| [stages-console-false-under-run](stages-console-false-under-run.kav) | stages | positive | `kavach run` makes no executable, so it prints as usual |
| [stages-console-false-built](stages-console-false-built.kav) | stages | positive | the built Windows window program prints nowhere, exit code 0 |
| [basic-display-name-desktop](basic-display-name-desktop.kav) | basic | positive | `display_name` is the `Name` of a Linux bundle's `.desktop` file |
| [basic-categories-desktop](basic-categories-desktop.kav) | basic | positive | `categories` are its `Categories` line; `Name` is the package's name, `Comment` its description |
| [basic-company-not-in-desktop](basic-company-not-in-desktop.kav) | basic | positive | `company` adds no line to the `.desktop` file |
| [basic-copyright-not-in-desktop](basic-copyright-not-in-desktop.kav) | basic | positive | `copyright` adds no line to the `.desktop` file |
| [basic-identifier-in-file-type](basic-identifier-in-file-type.kav) | basic | positive | `identifier` names a file type's new type in the bundle's `notes.xml` |
| [basic-file-types-default-identifier](basic-file-types-default-identifier.kav) | basic | positive | `file_types` with the default identifier `local.notes` in `notes.xml` |
| [basic-url-schemes-link-as-argument](basic-url-schemes-link-as-argument.kav) | basic | positive | `url_schemes`: the link the app opens is an argument for `cli.args()` |
| [inputs-links-and-file-types.cases.toml](inputs-links-and-file-types.cases.toml) | inputs | positive, 10 rows | schemes with `+`, `-`, `.` and digits, two schemes, extensions with `.`, `-` and `_`, two extensions, two file types, empty lists |
| [misuse-links-and-file-types.cases.toml](misuse-links-and-file-types.cases.toml) | misuse | negative, 12 rows | schemes with a capital, a leading digit, `_`, `:` or nothing; file types with an empty or tabbed name, no extension, an extension with a leading or trailing `.` or a space, one extension in two types |
| [mix-links-and-files-opened](mix-links-and-files-opened.kav) | mix | positive | links and files told apart in a loop over the arguments, a `file:` URL too |
| n/a | misuse | | `display_name`, `categories` and `identifier` broken: the rows of [misuse-app-settings](misuse-app-settings.cases.toml); `company` and `copyright` take any text (10.17), so they have no misuse |
| n/a | basic | | the `.desktop` file with `url_schemes` or `file_types`: 10.17 shows its `Exec` and `MimeType` lines but not where `MimeType` goes among the others, so no case compares the whole file; macOS's `Info.plist`: its keys are given, not its text |
| n/a | stages | | links and file types on Windows: nothing is written yet (10.17), and the settings are checked, as [misuse-links-and-file-types](misuse-links-and-file-types.cases.toml) shows at every stage |
