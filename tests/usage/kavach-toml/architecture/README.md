# kavach-toml/architecture

`[architecture]`: the layers and module rules the compiler enforces ([12.4](../../../../docs/spec/12-maintainability.md#124-architecture-rules)). Each folder or module it names must exist, and a `use` that breaks a rule is a `wrong-place` error.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-layers](basic-layers.kav) | basic | positive | `layers` and `[architecture.modules]` are accepted |
| [forms.cases.toml](forms.cases.toml) | forms | positive, 5 rows | `layers` under a header, as a dotted key, an inline table, literal strings, a list over lines |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 5 rows | two and four layers; a module that may use one, several or none |
| [nest.cases.toml](nest.cases.toml) | nest | positive, 4 rows | `[architecture.modules]` as a table, after `layers`, inline, one table per module |
| [places.cases.toml](places.cases.toml) | places | positive, 3 rows | `[architecture]` in a workspace root, a member, or both (12.2: each member's own) |
| [mix-with-limits](mix-with-limits.kav) | mix | positive | beside `[limits]` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | an empty section, no layers, one layer, empty modules, a deep module |
| [misuse-misspelled-section.cases.toml](misuse-misspelled-section.cases.toml) | misuse | negative, 4 rows | a misspelled `[architecture]` is a section kavach.toml doesn't have |
| [recipes-company-layers](recipes-company-layers.kav) | recipes | positive | a company's layers and module rules in its workspace root |
| [recipes-layers-for-a-shop](recipes-layers-for-a-shop.kav) | recipes | positive | `layers` written down, and an app that keeps to them |
| [recipes-who-may-use-whom](recipes-who-may-use-whom.kav) | recipes | positive | `[architecture.modules]` rules the code keeps to |
| n/a | types | | the keys take lists of text (12.4); another type isn't covered (group README) |
| n/a | chain | | a setting gives no value that feeds a next call |
| n/a | fails | | its rules are checked when compiling (12.4), so nothing fails while running |
| n/a | layout | | TOML's own layout (spaces, comments, blank lines) is read by the TOML reader; the tool's layout variants rewrite Kavach code only |
| [misuse-breaks-a-rule.cases.toml](misuse-breaks-a-rule.cases.toml) | misuse | negative, 3 rows | a `use` that `layers` or `may_use` doesn't allow |
| [misuse-no-such-folder](misuse-no-such-folder.kav) | misuse | negative | a layer with no folder or module of its name |
| n/a | stages | | the same rules in every command that compiles (12.4) |
