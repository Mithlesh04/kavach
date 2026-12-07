# kavach-toml/file

The file `kavach.toml` as a whole: a program with none, one that sets nothing, sections it doesn't have, and sections working together. Every key has a default ([10.11](../../../../docs/spec/10-modules-and-packages/11-settings-reference.md)), so a file that sets nothing behaves as defaults only. A section that isn't listed is an error, so a misspelling is never ignored.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-no-kavach-toml](basic-no-kavach-toml.kav) | basic | positive | a lone file gets every default |
| [basic-defaults-only.cases.toml](basic-defaults-only.cases.toml) | basic | positive, 5 rows | empty, comment-only and nearly empty files set nothing |
| [mix-sections.matrix.toml](mix-sections.matrix.toml) | mix | positive | `[run]`, `[limits]`, `[log]`, `[capabilities]` and `[env.vars]` in one file |
| [misuse-unknown-section.cases.toml](misuse-unknown-section.cases.toml) | misuse | negative, 6 rows | a section kavach.toml doesn't have is an error |
| [recipes-shop-service](recipes-shop-service.kav) | recipes | positive | a shop's whole project settings, used by its program |
| n/a | fails | | a file that isn't valid TOML: the spec doesn't say what happens |
| n/a | stages | | the file is read when compiling, the same by every command |
