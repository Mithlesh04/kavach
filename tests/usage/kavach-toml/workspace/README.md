# kavach-toml/workspace

`[workspace] members`: the packages built and tested together, `*` matching any folder name ([10.14](../../../../docs/spec/10-modules-and-packages/14-workspaces.md)). The section is accepted but not read yet (10.11), so the cases show only that a root package with it runs.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-members](basic-members.kav) | basic | positive | a root package with members |
| [misuse-unknown-key.cases.toml](misuse-unknown-key.cases.toml) | misuse | negative, 3 rows | keys `[workspace]` doesn't have |
| n/a | mix | | commands at the root running every member: not read yet |
| [stages-run-skips-unused-member](stages-run-skips-unused-member.kav) | stages | positive | `kavach run` at the root doesn't check a member it doesn't use |
| n/a | stages | | the other stage case is [syntax/workspace](../../syntax/workspace/stages-member-error-fails-check-and-build.kav): at the root, `check` and `build` run on every member |
