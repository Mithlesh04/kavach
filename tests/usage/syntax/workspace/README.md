# workspace

A workspace is several packages in one repository. The root `kavach.toml` lists them in `[workspace] members`, where `*` stands for any one folder name; the root may be a package too. Members use each other by `path`, as any package does. Spec [10.14](../../../../docs/spec/10-modules-and-packages/14-workspaces.md) and [12.2](../../../../docs/spec/12-maintainability.md#122-workspaces-many-packages-one-repository): each member's settings, `[limits]` among them, are its own, and the root's apply only to the root.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-root-uses-a-member](basic-root-uses-a-member.kav) | basic | positive | the root package uses a member listed by `packages/*` |
| [forms-members-named-one-by-one](forms-members-named-one-by-one.kav) | forms | positive | members named one folder at a time |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 4 rows | `members` as a `*` and a folder, the folder alone, the folder first, a `*` over its parent |
| [places-member-uses-a-member](places-member-uses-a-member.kav) | places | positive | one member uses another by `../money` |
| [mix-member-env-file-is-not-read](mix-member-env-file-is-not-read.kav) | mix | positive | a member's `.env` is not read by the root program |
| [mix-root-limits-not-on-members](mix-root-limits-not-on-members.kav) | mix | positive | the root's `[limits]` don't reach a member |
| [edges-folder-without-kavach-toml-is-no-member](edges-folder-without-kavach-toml-is-no-member.kav) | edges | positive | `packages/*` skips a folder with no `kavach.toml` |
| [misuse-member-file-over-its-limit](misuse-member-file-over-its-limit.kav) | misuse | negative | a member's own `[limits]` hold when the root is checked |
| [misuse-member-name-misspelled](misuse-member-name-misspelled.kav) | misuse | negative | a misspelled member name |
| [recipes-app-with-shared-libraries](recipes-app-with-shared-libraries.kav) | recipes | positive | the root app uses a member that uses another |
| [stages-member-error-fails-check-and-build](stages-member-error-fails-check-and-build.kav) | stages | negative | at the root, `check` and `build` fail on a member the root doesn't use |
| n/a | layout | | made by the tool from the cases above; `members` is a TOML list, which may go over lines without changing it |
| n/a | types | | `members` is a list of folder names as text (10.14); the types of every setting are in [kavach-toml](../../kavach-toml/README.md) |
| n/a | nest | | a member using a member is in [places](places-member-uses-a-member.kav) and [recipes](recipes-app-with-shared-libraries.kav); 10.14 doesn't say whether a member may hold a `[workspace]` of its own |
| n/a | chain | | a workspace is a setting of `kavach.toml` and gives no value |
| n/a | fails | | a workspace is read while compiling (10.14): its mistakes are compile errors ([misuse](misuse-member-name-misspelled.kav), [stages](stages-member-error-fails-check-and-build.kav)); nothing of it runs |

Not written: `kavach test` at the root over every member (the case has no tests to run), and what `kavach run` at the root does with a member the root doesn't use: 10.14 names only `check`, `test` and `build`.
