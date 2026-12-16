# kavach-toml/workspace

`[workspace] members`: the packages built and tested together, `*` matching any folder name ([10.14](../../../../docs/spec/10-modules-and-packages/14-workspaces.md)). At the root, `check`, `test` and `build` with no file run on every member, and `run` runs the root's own package, checking only the members it uses (10.14).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-members](basic-members.kav) | basic | positive | a root package with members |
| [misuse-unknown-key.cases.toml](misuse-unknown-key.cases.toml) | misuse | negative, 3 rows | keys `[workspace]` doesn't have |
| [misuse-what-it-may-not-be.cases.toml](misuse-what-it-may-not-be.cases.toml) | misuse | failure, 3 rows | a folder listed twice, or by a `*` and by name, a root program with no `[package]` |
| [misuse-a-member-with-members](misuse-a-member-with-members.kav) | misuse | failure | a member with a `[workspace]` of its own |
| [forms.cases.toml](forms.cases.toml) | forms | positive, 5 rows | `members` under a header, as a dotted key, an inline table, literal strings, a list over lines |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 5 rows | one folder, `*` last or in the middle, a pattern and a folder, each named |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 3 rows | an empty list, `*` skipping a folder with no `kavach.toml`, one folder of two |
| [recipes-tools-and-libraries](recipes-tools-and-libraries.kav) | recipes | positive | an app at the root with shared libraries and a tool |
| [recipes-an-app-and-an-admin-tool](recipes-an-app-and-an-admin-tool.kav) | recipes | positive | members named one by one |
| [recipes-two-libraries-by-a-pattern](recipes-two-libraries-by-a-pattern.kav) | recipes | positive | `libs/*` takes both libraries |
| n/a | places | | `[workspace]` goes in the root's `kavach.toml` (10.14), as every case here shows; whether a member may hold one of its own isn't said: see the report |
| n/a | types | | `members` takes a list of text (10.11); another type isn't covered (group README) |
| n/a | nest | | `[workspace]` has no sub-section (10.11) |
| n/a | chain | | a setting gives no value that feeds a next call |
| n/a | fails | | members are read when compiling (10.14): nothing about them fails while running |
| n/a | layout | | TOML's own layout (spaces, comments, blank lines) is read by the TOML reader; the tool's layout variants rewrite Kavach code only |
| n/a | mix | | commands at the root running every member: the `stages` rows below, and [test/places](../test/places.cases.toml) for `kavach test` |
| [stages-run-skips-unused-member](stages-run-skips-unused-member.kav) | stages | positive | `kavach run` at the root doesn't check a member it doesn't use |
| n/a | stages | | the other stage case is [syntax/workspace](../../syntax/workspace/stages-member-error-fails-check-and-build.kav): at the root, `check` and `build` run on every member |
