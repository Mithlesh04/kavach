# workspace

A workspace is several packages in one repository. The root `kavach.toml` lists them in `[workspace] members`, where `*` stands for any one folder name; the root may be a package too. Members use each other by `path`, as any package does. Spec [10.14](../../../../docs/spec/10-modules-and-packages/14-workspaces.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-root-uses-a-member](basic-root-uses-a-member.kav) | basic | positive | the root package uses a member listed by `packages/*` |
| [forms-members-named-one-by-one](forms-members-named-one-by-one.kav) | forms | positive | members named one folder at a time |
| [places-member-uses-a-member](places-member-uses-a-member.kav) | places | positive | one member uses another by `../money` |
| [mix-member-env-file-is-not-read](mix-member-env-file-is-not-read.kav) | mix | positive | a member's `.env` is not read by the root program |
| [misuse-member-name-misspelled](misuse-member-name-misspelled.kav) | misuse | negative | a misspelled member name |
| [recipes-app-with-shared-libraries](recipes-app-with-shared-libraries.kav) | recipes | positive | the root app uses a member that uses another |
| [stages-member-error-fails-check-and-build](stages-member-error-fails-check-and-build.kav) | stages | negative | at the root, `check` and `build` fail on a member the root doesn't use |

Not written: `kavach test` at the root over every member (the case has no tests to run), and what `kavach run` at the root does with a member the root doesn't use: 10.14 names only `check`, `test` and `build`.
